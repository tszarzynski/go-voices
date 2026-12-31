import CoreText
import OSLog
import SwiftUI

/// Design tokens: flat greys with the GO:KEYS red as the one accent, in the
/// spirit of a DAW's browser. The selected part is lit amber, as a
/// Roland backlit LCD. A Red or a Dark frame; nothing else changes.
enum GoKeys {
    /// The keyboard's red: its body, the round buttons' rims, what's on,
    /// and what's changed (Edited, a changed knob's ring).
    static let accent = Color(hex: 0xE0242B)

    static let background = Color(hex: 0x1C1C1C) // the list
    static let panel = Color(hex: 0x272727) // the strips above and below it
    static let control = Color(hex: 0x353535) // wells: knob faces, key bars, key caps
    static let controlPressed = Color(hex: 0x444444)
    static let line = Color(hex: 0x111111) // 1px borders between controls
    static let inset = Color(hex: 0x141414) // a readout or graph set into a card

    static let text = Color(hex: 0xE4E4E4)
    /// Text selected in a list: brighter than the rest.
    static let selectedText = Color.white
    static let dim = Color(hex: 0xA3A3A3) // small print and labels
    static let faint = Color(hex: 0x5E5E5E) // an unset star, the least there is

    // One opacity scale: everything faded or tinted is one of these, or
    // a named constant in the one component that uses it.
    /// A tint behind: a graph's fill, a range's lane.
    static let wash = 0.15
    /// A diagram's rest, faded so the path picked leads.
    static let faded = 0.3
    /// What's switched off or can't be used yet, faded by this.
    static let disabled = 0.4
    /// What's off but still shown whole (an off layer's pad, a muted
    /// part, a block that does nothing), faded by this: less than what
    /// can't be used.
    static let off = 0.55
    /// A button held down.
    static let pressed = 0.7

    // Lines: every stroke is one of these.
    /// A border, a divider: one point.
    static let hairline: CGFloat = 1
    /// A round button's ring, a dotted line, a curve: a little heavier.
    static let ring: CGFloat = 1.5

    // A keyboard's keys: the ruler's white and black keys; the white is
    // also any range of keys that's played but not selected (a preset's
    // parts, a layer's keys).
    static let keys = Color(hex: 0x6E6E6E)
    static let keysBlack = background

    // The pads' two dotted finishes and the text on them. Small print on
    // silver reaches 4.5:1 over its dots (a lane's category, its keys).
    static let silver: UInt32 = 0xA8A8A8
    static let silverDots: UInt32 = 0x8E8E8E
    static let onSilver = Color(hex: 0x1A1A1A)
    static let onSilverDim = Color(hex: 0x333333)
    static let wine: UInt32 = 0x4A1418
    static let wineDots: UInt32 = 0x6A2228
    static let onWine = text
    static let onWineDim = Color(hex: 0xC29A9D)
    /// A round button's ring on the page: wine, lifted to show on it.
    static let wineRing = Color(hex: 0x8C3038)
    /// A pad not lit, as the keyboard's Loop Mix pads are when dark: a
    /// little above the page, its dots just showing.
    static let unlit: UInt32 = 0x2C2C2C
    static let unlitDots: UInt32 = 0x3A3A3A

    // The selected part: lit, as a backlit amber LCD, with dark text.
    static let lit: UInt32 = 0xFF7A0F
    static let litDots: UInt32 = 0xF06E08
    /// In the Dark theme, turned down a little so it doesn't glare.
    static let litDark: UInt32 = 0xE06A10
    static let litDarkDots: UInt32 = 0xD2620C
    static let onLit = Color(hex: 0x2E0F00)
    /// 5:1 over the lit dots; 3.9:1 in the Dark theme's dimmer lit.
    static let onLitDim = Color(hex: 0x4A1F02)

    // LEDs, and the favourite star's amber.
    static let green = Color(hex: 0x4CD964)
    static let amber = Color(hex: 0xFFB020)
    static let red = Color(hex: 0xFF4D4D)

    /// The frame's look, from the Mac's View menu.
    @MainActor static var look: Look { Appearance.shared.look }

    /// Spacing and sizes. On the Mac, at its Text Size; elsewhere, 1.
    @MainActor static var scale: CGFloat {
        #if os(macOS)
        Appearance.shared.size.scale
        #else
        1
        #endif
    }

    /// A size in points, at `scale`.
    @MainActor static func s(_ points: CGFloat) -> CGFloat { points * scale }

    /// Text and icons. On the Mac, at its Text Size; elsewhere, 1.
    @MainActor static var textScale: CGFloat {
        #if os(macOS)
        Appearance.shared.size.textScale
        #else
        1
        #endif
    }

    /// A text or icon size in points, at `textScale`.
    @MainActor static func t(_ points: CGFloat) -> CGFloat { points * textScale }

    // One spacing scale: every gap and inset is one of these.
    /// A kit pad's lines, and its inset round them: 2 points at every
    /// text size, as they were drawn.
    static let snug: CGFloat = 2
    /// Pads joined in a group.
    @MainActor static var joined: CGFloat { GoKeys.s(3) }
    /// An icon to its text, inside a control; a heading to its hint.
    @MainActor static var tight: CGFloat { GoKeys.s(4) }
    /// Between controls in a row, lanes and a card's lines; a heading to
    /// its card; inside controls, wells and cards.
    @MainActor static var gap: CGFloat { GoKeys.s(8) }
    /// Every panel's edge; a lane's text from its end.
    @MainActor static var page: CGFloat { GoKeys.s(12) }
    /// Between sections and groups.
    @MainActor static var section: CGFloat { GoKeys.s(24) }
    /// The red between panels, and round them.
    @MainActor static var frame: CGFloat { GoKeys.s(10) }
    /// One row's height: a lane, Add part, the keyboard, a row of a list
    /// (and so its selection's outline).
    @MainActor static var row: CGFloat { GoKeys.s(32) }
    /// Room on a list row's right for an overlay scroll bar.
    @MainActor static var scrollBarInset: CGFloat { GoKeys.s(16) }
    /// A settings cell's width: a knob and its label.
    @MainActor static var cell: CGFloat { GoKeys.s(70) }
    /// A bare icon's tap target, across and (outside a lane) up.
    @MainActor static var target: CGFloat { GoKeys.s(24) }
    /// A small round mark: a block's edited dot, the Looper's beat.
    @MainActor static var dot: CGFloat { GoKeys.s(6) }
    /// A layer lane's key or velocity band.
    @MainActor static var band: CGFloat { GoKeys.s(18) }
    /// A lane's height: a row, or two and the gap between while it's the
    /// selected one (its name larger, and a second line).
    @MainActor static func lane(selected: Bool) -> CGFloat { selected ? row * 2 + gap : row }
    /// The corners of everything inside a panel: pads, fields, readouts.
    @MainActor static var radius: CGFloat { GoKeys.s(4) }
    /// A panel's corners, and a diagram's rounded passages.
    @MainActor static var panelRadius: CGFloat { GoKeys.s(12) }
    /// The tree's width: 220 points at Comfortable.
    @MainActor static var tree: CGFloat { GoKeys.s(244) }
    /// The sound list's narrowest.
    @MainActor static var listMin: CGFloat { GoKeys.s(300) }
    /// From this width, a sound's row has room for its tags and number.
    @MainActor static var soundDetails: CGFloat { GoKeys.s(380) }
    /// From this width, a preset's row has room for its marks and what's in it.
    @MainActor static var presetDetails: CGFloat { GoKeys.s(480) }
    /// The Edit panel's narrowest: its tabs, Compare and the longest Reset
    /// on one row.
    @MainActor static var editorMin: CGFloat { GoKeys.s(560) }
    /// The window's narrowest: the tree, the list and the Edit panel side
    /// by side, with the frame round and between them.
    @MainActor static var windowMin: CGFloat { tree + listMin + editorMin + frame * 4 }
    /// Round an empty list's message.
    @MainActor static var empty: CGFloat { GoKeys.s(40) }

    /// The typeface for the controls and text: rows, names, buttons.
    static let textFace = "Space Grotesk"
    /// The typeface for the panel's labels: titles and group headings.
    static let labelFace = "Quicksand"
    /// The typeface for readouts: addresses, values, keys, counts.
    static let readoutFace = "JetBrains Mono"

    /// Registers the bundled fonts (all SIL OFL) with CoreText, after the
    /// GO:KEYS panel: Quicksand for its labels, Space Grotesk for controls
    /// and text, JetBrains Mono for readouts.
    static func registerFonts() {
        for name in ["SpaceGrotesk-Variable", "Quicksand-Variable", "JetBrainsMono-Variable"] {
            // Missing or refused, the system font stands in: say so.
            guard let url = Bundle.main.url(forResource: name, withExtension: "ttf") else {
                fontLog.error("font \(name, privacy: .public) isn't in the app")
                continue
            }
            var error: Unmanaged<CFError>?
            if !CTFontManagerRegisterFontsForURL(url as CFURL, .process, &error) {
                let reason = error?.takeRetainedValue().localizedDescription ?? "unknown"
                fontLog.error("font \(name, privacy: .public) not registered: \(reason, privacy: .public)")
            }
        }
    }
}

private let fontLog = Logger(goVoices: "fonts")

extension Color {
    init(hex: UInt32) {
        self.init(
            red: Double((hex >> 16) & 0xFF) / 255,
            green: Double((hex >> 8) & 0xFF) / 255,
            blue: Double(hex & 0xFF) / 255
        )
    }
}

extension Font {
    /// `family` (text unless given) at `weight`, at `GoKeys.textScale` and
    /// scaled with Dynamic Type relative to `style`.
    @MainActor static func ui(
        _ size: CGFloat,
        weight: Font.Weight = .regular,
        relativeTo style: Font.TextStyle = .body,
        family: String = GoKeys.textFace
    ) -> Font {
        .custom(family, size: GoKeys.t(size), relativeTo: style).weight(weight)
    }
}

/// The Mac's View menu's choices, Text Size and Theme, kept between
/// launches. Views read them through `GoKeys`, so a change draws them
/// again as they are, state and all.
@MainActor
@Observable
final class Appearance {
    static let shared = Appearance()

    var size = TextSize(rawValue: UserDefaults.standard.string(forKey: TextSize.key) ?? "") ?? .comfortable {
        didSet { UserDefaults.standard.set(size.rawValue, forKey: TextSize.key) }
    }

    var look = Look(rawValue: UserDefaults.standard.string(forKey: Look.key) ?? "") ?? .red {
        didSet { UserDefaults.standard.set(look.rawValue, forKey: Look.key) }
    }
}

/// The frame round the panels: the GO:KEYS red, or dark, easier on the
/// eyes for long sessions. The Mac's View menu's Theme.
enum Look: String, CaseIterable, Identifiable {
    case red
    case dark

    /// Where it's kept.
    static let key = "look"

    var id: Self { self }

    var label: String {
        switch self {
        case .red: Wording.Appearance.red
        case .dark: Wording.Appearance.dark
        }
    }

    /// The frame's colour: darker than the panels it holds.
    var frame: Color {
        switch self {
        case .red: GoKeys.accent
        case .dark: Color(hex: 0x111111)
        }
    }

    /// The selected part's finish: lit, a little less in the dark.
    var lit: Pad {
        switch self {
        case .red: .lit
        case .dark: .litDark
        }
    }
}

/// How big the Mac draws everything: its View menu's Text Size.
enum TextSize: String, CaseIterable, Identifiable {
    /// As the iPad app looks on a Mac: iPad sizes at 77%.
    case compact
    /// A little under the iPad's: spacing at 90%, and text at 93% so a row
    /// is the Mac's 13 points and nothing is under 9.
    case comfortable

    /// Where it's kept.
    static let key = "textSize"

    var id: Self { self }

    var label: String {
        switch self {
        case .compact: Wording.Appearance.compact
        case .comfortable: Wording.Appearance.comfortable
        }
    }

    var scale: CGFloat {
        switch self {
        case .compact: 0.77
        case .comfortable: 0.9
        }
    }

    var textScale: CGFloat {
        switch self {
        case .compact: 0.77
        case .comfortable: 0.93
        }
    }
}

/// Text roles: every piece of text is one of these.
enum GoKeysText {
    /// The preset's name over the lanes; a sheet's title.
    case title
    /// A patch name in the list; the search field.
    case row
    /// A part's sound on its lane; Add part.
    case name
    /// A group's heading: the Edit panel's groups, the list's categories.
    case heading
    /// Small caps on controls and headings.
    case label
    /// Small print in words: a category, a device's state.
    case detail
    /// Numbers and keys read off the keyboard: an address, a value, a
    /// count, a range.
    case readout
    /// The note names on the drawn keyboard.
    case tick
    /// A quiet button's words, as they are: not caps, not a readout.
    case button
    /// The selected part's sound, large: on its lane and over its editors.
    case part
    /// The app's name, in About.
    case display
    /// A diagram block's main settings, larger than the rest; a layer
    /// card's wave.
    case summary

    @MainActor var font: Font {
        switch self {
        case .title: .ui(16, weight: .bold, relativeTo: .headline, family: GoKeys.labelFace)
        case .row: .ui(14)
        case .name: .ui(13, weight: .semibold, relativeTo: .subheadline)
        case .heading: .ui(14, weight: .bold, relativeTo: .subheadline, family: GoKeys.labelFace)
        case .label: .ui(11, weight: .semibold, relativeTo: .caption).monospacedDigit()
        case .detail: .ui(11, relativeTo: .caption)
        case .readout: .ui(11, relativeTo: .caption, family: GoKeys.readoutFace)
        case .tick: .ui(10, weight: .bold, relativeTo: .caption2, family: GoKeys.labelFace)
        case .button: .ui(12, weight: .medium, relativeTo: .caption)
        case .part: .ui(21, weight: .semibold, relativeTo: .title3)
        case .display: .ui(26, weight: .bold, relativeTo: .title, family: GoKeys.labelFace)
        case .summary: .ui(16, weight: .semibold, relativeTo: .headline)
        }
    }

    var tracking: CGFloat {
        switch self {
        case .label: 0.6
        case .title: 1.2
        case .row, .name, .heading, .detail, .readout, .tick, .button, .part, .display, .summary: 0
        }
    }
}

/// Icon sizes: every symbol is one of these.
enum GoKeysIcon {
    /// In a round button: a selected lane's Mute, a track's Record. About
    /// a third of the circle across, as the keyboard's buttons have it.
    case round
    /// An icon that's a button on its own: a lane's Mute, a card's power,
    /// Back; and a card's or block's heading icon.
    case control
    /// Beside words, as part of them: the search glass, a place's icon,
    /// a recording slot's dot.
    case inline
    /// A small mark: a disclosure chevron, an arrow, a play mark, a close
    /// cross.
    case mark

    @MainActor var font: Font {
        switch self {
        case .round: .system(size: GoKeys.t(12), weight: .medium)
        case .control: .system(size: GoKeys.t(12), weight: .semibold)
        case .inline: .system(size: GoKeys.t(11))
        case .mark: .system(size: GoKeys.t(9), weight: .bold)
        }
    }
}

extension Text {
    /// An upper-case label.
    init(caps text: String) { self.init(text.uppercased()) }

    @MainActor func goKeys(_ role: GoKeysText, color: Color = GoKeys.text) -> some View {
        goKeysType(role).foregroundStyle(color)
    }
}

extension View {
    /// A text role's type, its colour left to what's round it: a pad's
    /// or a button style's.
    @MainActor func goKeysType(_ role: GoKeysText) -> some View {
        font(role.font).tracking(role.tracking)
    }

    /// A symbol at one of the icon sizes.
    @MainActor func icon(_ size: GoKeysIcon) -> some View {
        font(size.font)
    }
}
