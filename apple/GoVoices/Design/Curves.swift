import App
import SwiftUI

/// A velocity curve's menu: each choice with its curve drawn beside it, as
/// the Parameter Guide draws them, and the curve picked on the menu.
struct CurveMenu: View {
    let control: ControlView
    let set: (Int16) -> Void

    var body: some View {
        let picked = control.choices.firstIndex { $0.value == control.value }
        FlatMenu(
            title: picked.map(VelocityCurve.name) ?? control.text,
            label: control.label,
            help: control.tooltip("\(Wording.tap) to choose."),
            image: picked.map(VelocityCurve.image)
        ) {
            // A picker, inline: a tick by the curve picked, and each one's
            // picture (a toggle's label loses it).
            Picker(control.label, selection: Binding(get: { control.value }, set: set)) {
                ForEach(Array(control.choices.enumerated()), id: \.element.value) { index, choice in
                    Label { Text(VelocityCurve.name(index)) } icon: { VelocityCurve.image(index) }
                        .tag(choice.value)
                }
            }
            .pickerStyle(.inline)
            .labelsHidden()
        }
    }
}

/// How hard you play (left to right) against how much it changes (bottom
/// to top), for curve `curve`: 0 Fixed, 1–7 Roland's.
struct VelocityCurve: Shape {
    let curve: Int

    static func name(_ curve: Int) -> String {
        switch curve {
        case 0: "Fixed"
        case 1: "1  Linear"
        case 2: "2  Exponential"
        case 3: "3  Steep exponential"
        case 4: "4  Logarithmic"
        case 5: "5  Steep logarithmic"
        case 6: "6  S-curve"
        default: "7  Reverse S"
        }
    }

    /// The curve drawn small, in white (a template image takes the menu's
    /// grey).
    @MainActor
    static func image(_ curve: Int) -> Image {
        if let image = cache[curve] { return image }
        let side: CGFloat = 16
        let drawing = VelocityCurve(curve: curve)
            .stroke(.white, style: StrokeStyle(lineWidth: 1.5, lineCap: .round, lineJoin: .round))
            .padding(2)
            .frame(width: side, height: side)
        let renderer = ImageRenderer(content: drawing)
        renderer.scale = 2
        #if os(macOS)
        guard let rendered = renderer.nsImage else { return Image(systemName: "chart.line.uptrend.xyaxis") }
        let image = Image(nsImage: rendered)
        #else
        guard let rendered = renderer.uiImage else { return Image(systemName: "chart.line.uptrend.xyaxis") }
        let image = Image(uiImage: rendered.withRenderingMode(.alwaysOriginal))
        #endif
        cache[curve] = image
        return image
    }

    @MainActor private static var cache: [Int: Image] = [:]

    func path(in rect: CGRect) -> Path {
        Path { path in
            let point = { (x: CGFloat) in
                CGPoint(x: rect.minX + x * rect.width, y: rect.maxY - level(x) * rect.height)
            }
            path.move(to: point(0))
            for step in 1...24 {
                path.addLine(to: point(CGFloat(step) / 24))
            }
        }
    }

    /// The curve's level at `x`, both 0–1.
    private func level(_ x: CGFloat) -> CGFloat {
        switch curve {
        case 0: return 0.6
        case 1: return x
        case 2: return x * x
        case 3: return pow(x, 4)
        case 4: return 1 - (1 - x) * (1 - x)
        case 5: return 1 - pow(1 - x, 4)
        case 6: return x * x * x / (x * x * x + pow(1 - x, 3))
        default:
            // Up fast, a flat middle, up fast again.
            let centred = 2 * x - 1
            return 0.5 + (centred < 0 ? -1 : 1) * pow(abs(centred), 1.0 / 3) / 2
        }
    }
}
