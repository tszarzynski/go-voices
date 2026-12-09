import SwiftUI

/// The pictures in Help: how parts sit on the keys, what a sound is made
/// of, and the two effect wirings. Drawn, so they follow the theme and the
/// text size.
enum HelpDiagram {
    case splitAndLayer
    case sound
    case effects

    @MainActor @ViewBuilder
    var view: some View {
        switch self {
        case .splitAndLayer:
            HStack(alignment: .top, spacing: GoKeys.section) {
                LanesDiagram(caption: "Split: side by side", layered: false)
                LanesDiagram(caption: "Layer: over the same keys", layered: true)
            }
        case .sound:
            VStack(alignment: .leading, spacing: GoKeys.page) {
                Flow(stages: [["Layer 1", "Layer 2", "Layer 3", "Layer 4"], ["Mix"], ["Part"], ["Effects"]], lit: 0)
                Caption("Each layer:")
                Flow(stages: [["Wave"], ["Pitch"], ["Filter"], ["Amp"]], lit: nil, small: true)
            }
        case .effects:
            VStack(alignment: .leading, spacing: GoKeys.page) {
                Caption("Split: a part picks Effect 1 or 2")
                Flow(stages: [["Part"], ["Effect 1", "Effect 2"], ["Keyboard"], ["Out"]], lit: 1)
                Caption("Chain: a part joins at its effect and goes on through the rest")
                Flow(stages: [["Part"], ["Effect 1"], ["Effect 2"], ["Effect 3"], ["Out"]], lit: 1)
            }
        }
    }

    /// What the picture shows, for VoiceOver.
    var description: String {
        switch self {
        case .splitAndLayer:
            "Two parts side by side split the keyboard; over the same keys they layer."
        case .sound:
            "Up to four layers, each a wave, pitch, filter and amp, go into the mix, then the part, then the effects."
        case .effects:
            "Split: a part goes through Effect 1 or 2, then Effect 3, then out. Chain: Effect 1, then 2, then 3, then out."
        }
    }
}

/// A diagram's small caption.
private struct Caption: View {
    let text: String
    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text).goKeys(.row, color: GoKeys.dim)
    }
}

/// Boxes left to right, joined by arrows; a stage of several boxes is
/// stacked, its boxes alternatives or side by side. The `lit` stage is
/// picked out in the pads' silver: the selected part's amber is too strong
/// for a picture, and the app draws no borders.
private struct Flow: View {
    let stages: [[String]]
    let lit: Int?
    var small = false

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            ForEach(Array(stages.enumerated()), id: \.offset) { index, stage in
                if index > 0 {
                    Image(systemName: Symbol.next)
                        .icon(.mark)
                        .foregroundStyle(GoKeys.dim)
                }
                VStack(spacing: GoKeys.joined) {
                    ForEach(stage, id: \.self) { name in
                        Text(name)
                            .goKeys(.row, color: index == lit ? Pad.silver.text : GoKeys.text)
                            .lineLimit(1)
                            .fixedSize()
                            .padding(.horizontal, GoKeys.gap)
                            .padding(.vertical, small ? GoKeys.joined : GoKeys.tight)
                            .frame(minWidth: GoKeys.s(small ? 44 : 56))
                            .background(
                                index == lit ? Pad.silver.base : GoKeys.control,
                                in: RoundedRectangle(cornerRadius: GoKeys.radius)
                            )
                    }
                }
            }
        }
    }
}

/// Two lanes over a keyboard: side by side (a split) or one over the
/// other on the same keys (a layer).
private struct LanesDiagram: View {
    let caption: String
    let layered: Bool

    private var width: CGFloat { GoKeys.s(220) }
    private var lane: CGFloat { GoKeys.s(20) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            VStack(alignment: .leading, spacing: GoKeys.joined) {
                if layered {
                    bar("Piano", lit: true, width: width)
                    bar("Strings", lit: false, width: width)
                } else {
                    HStack(spacing: GoKeys.joined) {
                        bar("Bass", lit: false, width: width * 0.4)
                        bar("Piano", lit: true, width: width * 0.6 - GoKeys.joined)
                    }
                }
                MiniKeys().frame(width: width, height: GoKeys.s(22))
            }
            Caption(caption)
        }
    }

    private func bar(_ name: String, lit: Bool, width: CGFloat) -> some View {
        Text(name)
            .goKeys(.detail, color: lit ? Pad.silver.text : GoKeys.text)
            .frame(width: width, height: lane)
            .background(lit ? Pad.silver.base : GoKeys.control, in: RoundedRectangle(cornerRadius: GoKeys.radius))
    }
}

/// A short keyboard: three octaves of white keys, the black ones over them.
private struct MiniKeys: View {
    /// How bright its white keys are.
    private static let whiteKey = 0.85
    var body: some View {
        Canvas { context, size in
            let whites = 21
            let key = size.width / CGFloat(whites)
            for n in 0..<whites {
                let rect = CGRect(x: CGFloat(n) * key, y: 0, width: key - 1, height: size.height)
                context.fill(Path(rect), with: .color(GoKeys.text.opacity(Self.whiteKey)))
                // Black keys after C, D, F, G and A.
                if [0, 1, 3, 4, 5].contains(n % 7) {
                    let black = CGRect(x: CGFloat(n + 1) * key - key * 0.3, y: 0, width: key * 0.6, height: size.height * 0.6)
                    context.fill(Path(black), with: .color(GoKeys.keysBlack))
                }
            }
        }
        .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius))
    }
}
