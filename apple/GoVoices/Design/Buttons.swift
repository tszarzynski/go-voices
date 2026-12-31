import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// The app's one dotted line: small silver dots, for the diagram's lines,
/// chevrons and frames, the settings' edge, and the outlines of Add part
/// and the picked layer.
enum Dotted {
    static let width = GoKeys.ring
    static var style: StrokeStyle { StrokeStyle(lineWidth: width, lineCap: .round, dash: [0.1, 4]) }
    /// Every dotted thing is silver: lines, chevrons, frames, outlines.
    static var line: Color { Pad.silver.base }
}

/// The one dotted outline: Add part, the selected layer card, the
/// diagrams' passages, their output and their sections (`radius` larger).
struct DottedOutline: View {
    var radius = GoKeys.radius

    var body: some View {
        RoundedRectangle(cornerRadius: radius)
            .strokeBorder(Dotted.line, style: Dotted.style)
    }
}

/// The window's body showing at a panel's four corners.
private struct PanelCorners: View {
    var body: some View {
        ZStack {
            corner(.topLeading)
            corner(.topTrailing)
            corner(.bottomLeading)
            corner(.bottomTrailing)
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private func corner(_ corner: Alignment) -> some View {
        Corner(alignment: corner, radius: GoKeys.panelRadius)
            .fill(GoKeys.look.frame)
            .frame(width: GoKeys.panelRadius * 2, height: GoKeys.panelRadius * 2)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: corner)
    }

    /// What a rounded rectangle leaves of a square corner.
    private struct Corner: Shape {
        let alignment: Alignment
        let radius: CGFloat

        func path(in rect: CGRect) -> Path {
            // The rounded rectangle whose corner this is, larger than the
            // square so only that corner of it is in it.
            let side = rect.width * 4
            let x = alignment.horizontal == .leading ? rect.minX : rect.maxX - side
            let y = alignment.vertical == .top ? rect.minY : rect.maxY - side
            let round = RoundedRectangle(cornerRadius: radius).path(in: CGRect(x: x, y: y, width: side, height: side))
            return Path(rect).subtracting(round)
        }
    }
}

extension View {
    /// A panel set into the red body: on the panel colour, its corners
    /// rounded. The body is drawn over its square corners rather than the
    /// panel masked to a round shape: a mask is redone for the whole panel
    /// at every frame it scrolls.
    @MainActor func panel() -> some View {
        background(GoKeys.panel)
            .clipped()
            .overlay { PanelCorners() }
    }

    /// A window's or sheet's ground, the same for each: dark, the accent
    /// tint, on `ground` (the panel; the main window's red body; the
    /// looper's stage). Set at each one's root.
    func goKeysWindow(on ground: Color = GoKeys.panel) -> some View {
        background(ground.ignoresSafeArea())
            .tint(GoKeys.accent)
            .preferredColorScheme(.dark)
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

    /// A list row's insets (the page's on the left, `indent` more, and
    /// clear of the scroll bar on the right), filled lighter while `current`:
    /// the sound, preset and tree rows.
    @MainActor func listRow(current: Bool, indent: CGFloat = 0) -> some View {
        modifier(ListRowInset(current: current, indent: indent))
    }
}

private struct ListRowInset: ViewModifier {
    let current: Bool
    let indent: CGFloat
    @Environment(\.scrollerWidth) private var scroller

    func body(content: Content) -> some View {
        ScrolledInset(
            scroller: scroller, leading: GoKeys.page + indent, trailing: GoKeys.scrollBarInset, besideBar: GoKeys.gap
        ) { content }
            .selectedRim(current)
    }
}

extension View {
    /// A card row's insets, at least a row high: the device, setting and
    /// switch rows.
    @MainActor func rowInset() -> some View {
        padding(.horizontal, GoKeys.page)
            .padding(.vertical, GoKeys.gap)
            .frame(minHeight: GoKeys.row)
    }
}

extension Text {
    /// A list row's name: bolder and lighter while it's the current one.
    @MainActor func rowTitle(current: Bool) -> some View {
        goKeys(.row, color: current ? GoKeys.selectedText : GoKeys.text)
            .fontWeight(current ? .semibold : .regular)
    }
}

extension View {
    /// Tells VoiceOver it's the one picked while `on`.
    func selectedTrait(_ on: Bool) -> some View {
        accessibilityAddTraits(on ? .isSelected : [])
    }

    /// Something to tap that isn't a Button: a button to VoiceOver, the one
    /// picked while `on`.
    func buttonTrait(selected on: Bool) -> some View {
        accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }

    /// Picked by a tap, as a pad or a lane is: `action` on a tap and on
    /// VoiceOver's activate, a button to VoiceOver, picked while `selected`.
    func selectable(_ selected: Bool, action: @escaping () -> Void) -> some View {
        onTapGesture(perform: action)
            .buttonTrait(selected: selected)
            .accessibilityAction { action() }
    }
}

/// A pad button, as the keyboard's: small caps on a dotted pad, silver
/// when `on` (selected), wine-red otherwise. For what changes the sound
/// or the song, or saves it. Every pad is one of three sizes, so pads
/// line up as one row of keyboard pads.
struct PadButtonStyle: ButtonStyle {
    enum Size {
        /// As tall as a menu, at least `width` wide.
        case regular
        /// Shorter: in a toolbar, a row of scenes.
        case compact
        /// As tall as regular and as wide: an icon's.
        case square
    }

    var on = false
    var size = Size.regular
    /// One of a set of choices, or a switch: not picked (`on` false), its
    /// words recede, so the one picked leads. An action's pad stays at
    /// full strength.
    var choice = false
    /// Its finish when not `on`: wine, or silver where it heads a column
    /// of silver clips (the Looper's scenes).
    var pad = Pad.wine

    static var height: CGFloat { GoKeys.s(30) }
    static var compactHeight: CGFloat { GoKeys.s(24) }
    static var width: CGFloat { GoKeys.s(64) }

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, size == .square ? 0 : GoKeys.gap)
            .frame(
                minWidth: size == .square ? Self.height : size == .regular ? Self.width : nil,
                minHeight: size == .compact ? Self.compactHeight : Self.height
            )
            .modifier(PadFace(pad: on ? .silver : pad, pressed: configuration.isPressed, receded: choice && !on))
    }
}

/// A pad's face: its caps, its colour and its dotted fill.
struct PadFace: ViewModifier {
    let pad: Pad
    let pressed: Bool
    /// A choice not picked: its words in the pad's small-print colour.
    var receded = false

    func body(content: Content) -> some View {
        content
            .goKeysType(.label)
            .tracking(GoKeysText.label.tracking)
            .textCase(.uppercase)
            .foregroundStyle(receded ? pad.dim : pad.text)
            .lineLimit(1)
            .background { PadFill(pad: pad).brightness(pressed ? 0.08 : 0) }
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
            .focusEffectDisabled()
    }
}

/// A quiet button, for getting about: switching what's shown (tabs),
/// opening a window, About, Done, scanning. A grey well with its
/// words as they are, not in caps; silver when `on`. What changes the
/// sound or the song, or saves it, is a pad.
struct QuietButtonStyle: ButtonStyle {
    var on = false
    /// Shorter: in a toolbar.
    var compact = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .goKeysType(.button)
            .foregroundStyle(on ? GoKeys.onSilver : GoKeys.text)
            .lineLimit(1)
            .padding(.horizontal, GoKeys.gap)
            .frame(minHeight: compact ? PadButtonStyle.compactHeight : PadButtonStyle.height)
            .background(
                on ? Pad.silver.base : configuration.isPressed ? GoKeys.controlPressed : GoKeys.control,
                in: RoundedRectangle(cornerRadius: GoKeys.radius)
            )
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
            .focusEffectDisabled()
    }
}

/// A round icon button drawn on a pad, as printed on a display: the
/// selected lane's Mute, Solo, MIDI Only, Edit, and the looper's Arm,
/// Record, Capture, Overdub, Stop. An outline in the pad's text colour;
/// `on`, filled with it. `page`, on the page: a wine ring round a cream
/// symbol, filled cream while on; disabled, only its symbol fades, to a
/// faint grey, so a row's rings stay even.
struct RoundButtonStyle: ButtonStyle {
    let pad: Pad
    var on = false
    var page = false
    /// Its fill while on, with a cream symbol; the pad's text by default.
    var lit: Color?

    @Environment(\.isEnabled) private var enabled

    private var size: CGFloat { GoKeys.s(40) }

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .icon(.round)
            .foregroundStyle(
                on ? (lit == nil ? pad.base : GoKeys.text) : page && !enabled ? GoKeys.dim.opacity(GoKeys.off) : pad.text
            )
            .frame(width: size, height: size)
            .background {
                Circle().fill(on ? lit ?? pad.text : .clear)
                // A fine ring, as the keyboard's.
                Circle().strokeBorder(page && !on ? GoKeys.wineRing : lit ?? pad.text, lineWidth: GoKeys.ring)
            }
            .opacity(configuration.isPressed ? GoKeys.pressed : 1)
            .contentShape(Circle())
            .focusEffectDisabled()
    }
}

/// A small LED.
struct LedDot: View {
    let color: Color

    /// How much its rim shows.
    private static let rim = 0.5

    private var size: CGFloat { GoKeys.s(7) }

    var body: some View {
        // A light rim so it shows on the wine pads too.
        Circle().fill(color)
            .overlay { Circle().strokeBorder(GoKeys.text.opacity(Self.rim), lineWidth: GoKeys.hairline) }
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
                Image(systemName: Symbol.menu)
                    .icon(.mark)
                    .foregroundStyle(GoKeys.dim)
            }
            .padding(.horizontal, GoKeys.gap)
            // Wide enough to read a value whole; as wide as its cell.
            .frame(minWidth: GoKeys.s(120), maxWidth: .infinity, minHeight: PadButtonStyle.height)
            .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .overlay { RoundedRectangle(cornerRadius: GoKeys.radius).strokeBorder(GoKeys.control, lineWidth: GoKeys.hairline) }
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        }
        .menuStyle(.button)
        .menuIndicator(.hidden)
        .buttonStyle(.plain)
        // At least wide enough to read, as wide as its cell; a very long
        // value shrinks, then is cut in the middle.
        .fixedSize(horizontal: false, vertical: true)
        .help(help ?? Wording.Controls.choiceTip(label))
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
            Image(systemName: Symbol.favourite(on))
                .icon(.inline)
                .foregroundStyle(color)
                .frame(width: target, height: target)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(Wording.Controls.favouriteTip(on))
        .accessibilityLabel(Wording.Controls.favourite)
        .selectedTrait(on)
    }
}

/// An error, on a wine pad, with a button to dismiss it.
struct StatusLine: View {
    let status: String
    /// None for one that stays while it's true.
    var dismiss: (() -> Void)?

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Image(systemName: Symbol.warning)
                .icon(.inline)
                .foregroundStyle(Pad.wine.dim)
            Text(status).goKeys(.row, color: Pad.wine.text)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: GoKeys.tight)
            if let dismiss {
                Button(action: dismiss) {
                    Image(systemName: Symbol.close)
                        .icon(.mark)
                        .foregroundStyle(Pad.wine.dim)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Wording.Controls.dismiss)
            }
        }
        .rowInset()
        .background { PadFill(pad: .wine) }
    }
}

/// What a change just did that's easy to miss, with Undo beside it: a
/// sound picked over a part's edits. A grey well, not a warning; Undo a
/// pad, as it changes the sound.
struct NoticeLine: View {
    let notice: String
    let undo: () -> Void
    let dismiss: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Text(notice).goKeys(.row, color: GoKeys.text)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: GoKeys.tight)
            Button(Wording.Item.undo, action: undo)
                .buttonStyle(PadButtonStyle(size: .compact))
                .help(Wording.Controls.undoNoticeHint)
            Button(action: dismiss) {
                Image(systemName: Symbol.close)
                    .icon(.mark)
                    .foregroundStyle(GoKeys.dim)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Wording.Controls.dismiss)
        }
        .rowInset()
        .background(GoKeys.control, in: RoundedRectangle(cornerRadius: GoKeys.radius))
    }
}

/// Pads side by side, a little apart, as one control: as the keyboard's
/// row of pads.
/// A row of choice pads, the one picked lit: a setting's choices where they
/// fit, the Looper's launch quantise.
struct ChoicePads<Value: Hashable>: View {
    struct Choice: Identifiable {
        let value: Value
        let label: String
        var id: Value { value }
    }

    let choices: [Choice]
    let picked: Value
    var size = PadButtonStyle.Size.regular
    let set: (Value) -> Void

    var body: some View {
        ToggleGroup {
            ForEach(choices) { choice in
                Button(choice.label) { set(choice.value) }
                    .buttonStyle(PadButtonStyle(on: choice.value == picked, size: size, choice: true))
                    .selectedTrait(choice.value == picked)
            }
        }
        .fixedSize()
    }
}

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

/// A bare icon button: the symbol alone on a lane-high target, lit while
/// `on`, dim off. A lane's Mute, Solo and MIDI Only; a card's power;
/// Back. On a pad (a lane, a card), in its colours; on the page (`pad`
/// nil), in the page's.
struct IconButtonStyle: ButtonStyle {
    var pad: Pad?
    var on = false
    /// Its target's height: a lane's, where it's in one.
    var height = GoKeys.target

    private var color: Color {
        on ? pad?.text ?? GoKeys.text : pad?.dim ?? GoKeys.dim
    }

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .icon(.control)
            .foregroundStyle(color)
            .frame(width: GoKeys.target, height: height)
            .contentShape(Rectangle())
            .opacity(configuration.isPressed ? GoKeys.pressed : 1)
            .focusEffectDisabled()
    }
}

/// A lane's switch or action as an icon: round on the selected lane, bare
/// on the others'; lit while `on`. The parts' Mute, Solo and MIDI Only;
/// the tracks' Arm, Record, Capture, Overdub, Stop and Mute (round, on
/// the page: wine rings).
struct LaneButton: View {
    let symbol: String
    /// The lane it's on; none, on the page (the looper's tracks).
    let pad: Pad?
    var on = false
    /// The selected lane's: round. The others': bare.
    let round: Bool
    /// A round one's fill while on, if not the pad's text.
    var lit: Color?
    let action: () -> Void

    var body: some View {
        if round {
            Button(action: action) { Image(systemName: symbol) }
                .buttonStyle(RoundButtonStyle(pad: pad ?? .wine, on: on, page: pad == nil, lit: lit))
        } else {
            Button(action: action) { Image(systemName: symbol) }
                .buttonStyle(IconButtonStyle(pad: pad, on: on))
        }
    }
}

extension View {
    /// Keeps `width` as this view's width, as it's laid out.
    func measuredWidth(_ width: Binding<CGFloat>) -> some View {
        onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width.wrappedValue = $0 }
    }

    /// Keeps in `narrow` whether this view's narrower than `least`: set only
    /// as that changes, not at every width of a window being resized.
    func narrower(than least: CGFloat, _ narrow: Binding<Bool>) -> some View {
        onGeometryChange(for: Bool.self) { $0.size.width < least } action: { narrow.wrappedValue = $0 }
    }
}
