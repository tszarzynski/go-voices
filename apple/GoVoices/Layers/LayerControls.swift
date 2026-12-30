import App
import SwiftUI

/// Steps as bars, as a step sequencer draws them: drag across them to draw
/// a pattern. Each bar rises or falls from `from`: the step LFO's and a
/// step pan's middle, the bottom for steps that can't go below nothing
/// (the slicer's).
struct StepBars: View {
    let steps: [ControlView]
    var from: Int16 = 0
    /// What the steps are, for the tooltip: the step LFO's when empty.
    var about = ""
    let send: (Event) -> Void

    @State private var throttle = Throttle()
    /// Pressed on the bars: drawing.
    @GestureState private var drawing = false

    /// From the bottom: higher is more.
    private var rising: Bool { steps.allSatisfy { $0.min >= from } }

    /// How to draw them; for an effect's steps, what they do too.
    private var hint: String {
        if !about.isEmpty { return Wording.drawSteps(about) }
        return rising ? Wording.risingStepsHint : Wording.stepsHint
    }

    var body: some View {
        if about.isEmpty {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                graph
                caption.lineLimit(1)
            }
        } else {
            // An effect's steps take the card's width: what they do beside
            // them, not under, for less height.
            HStack(alignment: .center, spacing: GoKeys.page) {
                graph.frame(maxWidth: GoKeys.s(560))
                caption
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }

    private var caption: some View {
        Text(hint).goKeys(.detail, color: GoKeys.dim)
            .minimumScaleFactor(0.8)
            .accessibilityHidden(true)
    }

    /// The bars in a dark inset, as the envelopes' shapes. The drag is the
    /// bars' own, inside the inset's padding: its location maps to them.
    private var graph: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let width = size.width / CGFloat(max(steps.count, 1))
            let low = steps.first?.min ?? 0
            let high = max(steps.first?.max ?? 1, low + 1)
            // Where a value is drawn, top to bottom.
            let top = GoKeys.tight
            let bottom = rising ? size.height : size.height - GoKeys.tight
            let y = { (value: Int16) in
                bottom - CGFloat(value - low) / CGFloat(high - low) * (bottom - top)
            }
            let line = y(from)
            ZStack(alignment: .topLeading) {
                Rectangle().fill(GoKeys.dim.opacity(GoKeys.disabled))
                    .frame(height: GoKeys.hairline)
                    .offset(y: min(line, size.height - 1))
                ForEach(Array(steps.enumerated()), id: \.element.setting) { index, step in
                    let tip = y(step.value)
                    Rectangle()
                        .fill(step.edited ? GoKeys.text : GoKeys.keys)
                        .frame(width: max(width - 3, 1), height: max(abs(line - tip), 1))
                        .offset(x: CGFloat(index) * width + 1.5, y: min(min(line, tip), size.height - 1))
                }
            }
            // The whole graph takes the drag: the bars and the line alone
            // would leave only a strip along the top to hit.
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0)
                .updating($drawing) { _, drawing, _ in drawing = true }
                .onChanged { drag in
                    // Floored: a drag just left of the bars is no step.
                    let index = Int((drag.location.x / width).rounded(.down))
                    guard steps.indices.contains(index) else { return }
                    let step = steps[index]
                    let share = (bottom - drag.location.y) / (bottom - top)
                    let value = Int16((CGFloat(low) + share * CGFloat(high - low)).rounded())
                    let clamped = min(max(value, step.min), step.max)
                    // Each bar crossed keeps its last value.
                    if clamped != step.value { throttle(key: index) { send(step.set(clamped)) } }
                }
                .onEnded { _ in throttle.flush() })
            // Ended or cancelled by the system: the stroke is a step.
            .endsStep(while: drawing, throttle: throttle)
        }
        .padding(GoKeys.gap)
        .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .frame(height: GoKeys.s(110))
        .help(tip(
            Wording.Layers.stepsTip(about: about),
            hint
        ))
        // For VoiceOver, a step each to swipe up or down.
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Wording.Layers.steps)
        .accessibilityChildren {
            HStack(spacing: 0) {
                ForEach(Array(steps.enumerated()), id: \.element.setting) { index, step in
                    Rectangle()
                        .accessibilityLabel(Wording.Layers.step(index))
                        .accessibilityValue(step.text)
                        .accessibilityAdjustableAction { direction in
                            if let value = step.adjusted(direction) { send(step.set(value)) }
                        }
                }
            }
        }
    }
}

/// An envelope's shape: the points (0–1000 across and up) joined, and
/// filled below.
struct EnvelopeShape: View {
    /// Its line in a card: heavier than a block's.
    private static let framedLine: CGFloat = 2
    let points: [PointView]
    /// Its line; filled faintly below.
    var color = Pad.silver.base
    /// In its own dark inset, as a card draws it; bare in a block.
    var framed = true

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let at = { (point: PointView) in
                CGPoint(
                    x: CGFloat(point.x) / 1000 * size.width,
                    y: size.height - CGFloat(point.y) / 1000 * size.height
                )
            }
            let line = Path { path in
                guard let first = points.first else { return }
                path.move(to: at(first))
                for point in points.dropFirst() { path.addLine(to: at(point)) }
            }
            ZStack {
                Path { path in
                    path.addPath(line)
                    path.addLine(to: CGPoint(x: size.width, y: size.height))
                    path.addLine(to: CGPoint(x: 0, y: size.height))
                    path.closeSubpath()
                }
                // Filled in a card; a bare line in a block.
                .fill(color.opacity(framed ? GoKeys.wash : 0))
                line.stroke(color, style: StrokeStyle(lineWidth: framed ? Self.framedLine : GoKeys.ring, lineJoin: .round))
            }
        }
        .padding(framed ? GoKeys.gap : 0)
        .background(framed ? GoKeys.inset : .clear, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .accessibilityHidden(true)
    }
}

extension ControlView {
    /// The event that sets this control to `value`.
    func set(_ value: Int16) -> Event {
        switch setting {
        case let .part(control): .setControl(control: control, value: value)
        case let .layer(control): .setLayerControl(control: control, value: value)
        case let .key(wave, control): .setKeyControl(wave: wave, control: control, value: value)
        case let .route(route, part): .setRoute(route: route, part: part, value: value)
        }
    }

    /// The event that puts it back.
    var reset: Event {
        switch setting {
        case let .part(control): .resetControl(control)
        case let .layer(control): .resetLayerControl(control)
        case let .key(wave, control): .resetKeyControl(wave: wave, control: control)
        case let .route(route, part): .resetRoutePart(route: route, part: part)
        }
    }
}
