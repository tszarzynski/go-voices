import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// The GO:KEYS pads' finishes: dotted, silver-grey and wine-red; lit
/// amber, as a backlit LCD, for the selected part; and unlit, dark on the
/// page (a looper slot, a round button there).
enum Pad {
    case silver, wine, lit, litDark, unlit

    private var baseHex: UInt32 {
        switch self {
        case .silver: GoKeys.silver
        case .wine: GoKeys.wine
        case .lit: GoKeys.lit
        case .litDark: GoKeys.litDark
        case .unlit: GoKeys.unlit
        }
    }

    private var dotsHex: UInt32 {
        switch self {
        case .silver: GoKeys.silverDots
        case .wine: GoKeys.wineDots
        case .lit: GoKeys.litDots
        case .litDark: GoKeys.litDarkDots
        case .unlit: GoKeys.unlitDots
        }
    }

    var base: Color { Color(hex: baseHex) }

    /// A pad that lights when picked (a block, a layer, a lane): in the
    /// look's lit finish, silver otherwise.
    @MainActor static func picked(_ picked: Bool) -> Pad {
        picked ? GoKeys.look.lit : .silver
    }

    /// Text on it.
    var text: Color {
        switch self {
        case .silver: GoKeys.onSilver
        case .wine, .unlit: GoKeys.onWine
        case .lit, .litDark: GoKeys.onLit
        }
    }

    /// A round button's ring and symbol on it while off: its text, or on
    /// the page (unlit) dim, so only what's on stands out, as on the
    /// keyboard.
    var idle: Color {
        self == .unlit ? GoKeys.dim : text
    }

    /// Small print on it.
    var dim: Color {
        switch self {
        case .silver: GoKeys.onSilverDim
        case .wine: GoKeys.onWineDim
        case .lit, .litDark: GoKeys.onLitDim
        case .unlit: GoKeys.dim
        }
    }

    /// One repeat of its dots, drawn once: a pad is filled with it rather
    /// than with thousands of dots drawn one by one.
    var tile: CGImage {
        switch self {
        case .silver: Self.silverTile
        case .wine: Self.wineTile
        case .lit: Self.litTile
        case .litDark: Self.litDarkTile
        case .unlit: Self.unlitTile
        }
    }

    private static let silverTile = Pad.silver.makeTile()
    private static let wineTile = Pad.wine.makeTile()
    private static let litTile = Pad.lit.makeTile()
    private static let litDarkTile = Pad.litDark.makeTile()
    private static let unlitTile = Pad.unlit.makeTile()

    /// Two rows of dots a pitch apart, the second offset half a pitch, as a
    /// perforated sheet; at twice the points, for sharp dots.
    private func makeTile() -> CGImage {
        let pixels = 2.0
        let pitch = 3.0 * pixels
        let dot = 1.3 * pixels
        let width = Int(pitch), height = Int(pitch * 2)
        let cgColor = { (hex: UInt32) in
            CGColor(
                srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
                green: CGFloat((hex >> 8) & 0xFF) / 255,
                blue: CGFloat(hex & 0xFF) / 255,
                alpha: 1
            )
        }
        let context = CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB)!,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )!
        context.setFillColor(cgColor(baseHex))
        context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        context.setFillColor(cgColor(dotsHex))
        for (x, y) in [(pitch / 2, pitch / 2), (0, pitch * 1.5), (pitch, pitch * 1.5)] {
            context.fillEllipse(in: CGRect(x: x - dot / 2, y: y - dot / 2, width: dot, height: dot))
        }
        return context.makeImage()!
    }
}

/// A pad's face: its colour, dotted all over like the keyboard's pads,
/// with slightly rounded corners.
struct PadFill: View {
    let pad: Pad

    var body: some View {
        Rectangle()
            .fill(ImagePaint(image: Image(decorative: pad.tile, scale: 2)))
            .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius))
            .accessibilityHidden(true)
    }
}

/// A setup's parts as thin key-grey bars across the keyboard, one a line.
struct MiniZones: View {
    let zones: [KeysView]
    let keyboard: KeyAxis

    var body: some View {
        GeometryReader { proxy in
            let width = proxy.size.width
            let lane = (proxy.size.height - CGFloat(max(zones.count - 1, 0))) / CGFloat(max(zones.count, 1))
            ZStack(alignment: .topLeading) {
                Rectangle().fill(GoKeys.control)
                ForEach(Array(zones.enumerated()), id: \.offset) { row, zone in
                    let low = keyboard.clamp(Int(zone.low))
                    let high = keyboard.clamp(Int(zone.high))
                    let from = keyboard.x(low, width: width)
                    Rectangle().fill(GoKeys.keys)
                        .frame(width: max(keyboard.x(high + 1, width: width) - from, 2), height: lane)
                        .offset(x: from, y: CGFloat(row) * (lane + 1))
                }
            }
        }
        .accessibilityHidden(true)
    }
}
