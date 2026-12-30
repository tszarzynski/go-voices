import App
import SwiftUI

/// The mix's lanes: each layer's keys and the velocities it plays at, as
/// the part lanes show parts. Drag an end, or the middle to move both; a
/// lane's fades taper its ends. Pairs of layers sit under how they combine;
/// an off layer's lane says so, with its switch. Keys outside the part's
/// are shaded: a layer sounds only where both meet. Click a lane to pick
/// its layer, whose fades and exact values are in the cards below.
struct LayerRanges: View {
    let cards: [LayerCardView]
    let keyboard: KeyAxis
    let ticks: [NoteTick]
    /// The sound picks layers by velocity: else the velocity lanes are
    /// faded, as they count for nothing.
    let velocityLayers: Bool
    /// The pairs of layers, and how each combines.
    let pairs: [PairView]
    /// The part's keys.
    let part: KeysView
    let send: (Event) -> Void

    private static var velocities: KeyAxis { KeyAxis(first: 1, last: 127) }
    private static var number: CGFloat { GoKeys.s(28) }
    private static var velocityWidth: CGFloat { GoKeys.s(130) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            ForEach(Array(pairs.enumerated()), id: \.element.layers) { index, pair in
                heading(pair, first: index == 0)
                ForEach(cards.filter { pair.layers.contains($0.layer) }, id: \.layer) { card in
                    LayerLane(card: card, keyboard: keyboard, velocities: Self.velocities,
                              velocityLayers: velocityLayers, part: part, number: Self.number,
                              velocityWidth: Self.velocityWidth, send: send)
                }
            }
            // The keys under the lanes, and the velocities' scale.
            HStack(spacing: GoKeys.page) {
                Color.clear.frame(width: Self.number, height: 1)
                KeyRuler(ticks: ticks, keyboard: keyboard)
                HStack {
                    Text("\(Self.velocities.first)").goKeys(.readout, color: GoKeys.dim)
                    Spacer(minLength: 0)
                    Text("\(Self.velocities.last)").goKeys(.readout, color: GoKeys.dim)
                }
                .frame(width: Self.velocityWidth)
            }
        }
    }

    /// A pair's heading, `1 & 2 · Separate`; the velocity lanes' over the
    /// first.
    private func heading(_ pair: PairView, first: Bool) -> some View {
        HStack(spacing: GoKeys.page) {
            HStack(spacing: GoKeys.gap) {
                Text(caps: Wording.Layers.pair(pair.layers, pair.label))
                    .goKeys(.label, color: GoKeys.dim)
                if pair.partlyApart {
                    Text(Wording.Layers.partlyApart)
                        .goKeys(.detail, color: GoKeys.dim)
                        .lineLimit(1)
                        .truncationMode(.tail)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            Text(caps: first ? Wording.Layers.velocity : "")
                .goKeys(.label, color: GoKeys.dim)
                .frame(width: Self.velocityWidth)
        }
        .padding(.top, first ? 0 : GoKeys.gap)
    }
}

/// One layer's lane in the mix: its keys and its velocities, or Off.
private struct LayerLane: View {
    let card: LayerCardView
    let keyboard: KeyAxis
    let velocities: KeyAxis
    let velocityLayers: Bool
    let part: KeysView
    let number: CGFloat
    let velocityWidth: CGFloat
    let send: (Event) -> Void

    private var height: CGFloat { GoKeys.band }

    private var pad: Pad { Pad.picked(card.chosen) }

    var body: some View {
        HStack(spacing: GoKeys.page) {
            Text(Wording.number(Int(card.layer))).goKeys(.readout, color: GoKeys.dim)
                .frame(width: number, alignment: .leading)
            if card.on {
                keys
                velocityBand
            } else {
                off
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(card.label)
        .accessibilityValue(card.on ? card.detail : Wording.off)
    }

    private var keys: some View {
        RangeBand(
            axis: keyboard, low: card.low, high: card.high,
            fadeLow: card.fadeLow, fadeHigh: card.fadeHigh, pad: pad,
            text: card.keys,
            within: (Int(part.low), Int(part.high)),
            change: { low, high in
                pick()
                send(.setLayerKeys(low: UInt8(low), high: UInt8(high)))
            },
            tap: pick,
            reset: {
                pick()
                send(.resetLayerKeys)
            }
        )
        .help(keysHelp)
    }

    private var velocityBand: some View {
        RangeBand(
            axis: velocities, low: card.velocityLow, high: card.velocityHigh,
            fadeLow: card.velocityFadeLow, fadeHigh: card.velocityFadeHigh, pad: pad,
            text: Wording.range(card.velocityLow, card.velocityHigh),
            change: { low, high in
                pick()
                send(.setLayerVelocities(low: UInt8(low), high: UInt8(high)))
            },
            tap: pick
        )
        .frame(width: velocityWidth)
        .inactive(!velocityLayers)
        .help(velocityHelp)
    }

    /// Off: nothing it plays matters; its switch, here.
    private var off: some View {
        HStack(spacing: GoKeys.tight) {
            // Light on the panel, as on a wine pad.
            Button {
                send(.toggleLayer(card.layer))
            } label: { Image(systemName: Symbol.power) }
            .buttonStyle(IconButtonStyle(pad: .wine, on: true, height: height))
            .help(Wording.Layers.offTip(card.label))
            Text(Wording.off).goKeys(.readout, color: GoKeys.dim)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .frame(height: height)
    }

    private var keysHelp: String {
        Wording.Layers.keysTip(card.label)
    }

    private var velocityHelp: String {
        Wording.Layers.velocityTip(card.label, velocityLayers: velocityLayers)
    }

    /// Picks this layer, so a drag sets its ranges.
    private func pick() {
        if !card.chosen { send(.selectLayer(card.layer)) }
    }
}

/// A range on an axis, as a part lane's band: drag an end, or the middle to
/// move both; a tap picks. Its fades taper its ends.
private struct RangeBand: View {
    /// How dark the shade out of play is.
    private static let shaded = 0.7
    let axis: KeyAxis
    let low: UInt8
    let high: UInt8
    let fadeLow: UInt8
    let fadeHigh: UInt8
    let pad: Pad
    /// Its range in words, on the band where it fits: `Up to B3`, `1–127`.
    var text = ""
    /// Values outside these are shaded: out of play.
    var within: (low: Int, high: Int)?
    let change: (Int, Int) -> Void
    let tap: () -> Void
    /// Double-click: the range put back, if it can be.
    var reset: (() -> Void)?

    /// What's held and where it's got to, while dragging; put back when
    /// the drag ends or the system cancels it.
    @GestureState private var dragging: (grip: RangeGrip.Grip, at: Int)?
    private var height: CGFloat { GoKeys.band }

    var body: some View {
        GeometryReader { proxy in
            let width = proxy.size.width
            let grip = RangeGrip(keyboard: axis, low: low, high: high)
            ZStack(alignment: .topLeading) {
                band(grip: grip, width: width)
                if let within { shade(within, width: width) }
            }
            .contentShape(Rectangle())
            .gesture(drag(grip: grip, width: width))
            // Moved, then ended or cancelled by the system: a step. A click
            // moves nothing.
            .endsStep(while: dragging != nil)
            .simultaneousGesture(TapGesture(count: 2).onEnded { reset?() })
            .rangeCursor { grip.grab(at: $0, width: width) }
        }
        .frame(height: height)
    }

    /// Where `value` is across `width`.
    private func x(_ value: Int, width: CGFloat) -> CGFloat {
        axis.x(axis.clamp(value), width: width)
    }

    /// Its lane, its fades tapering into it, the band and its range.
    @ViewBuilder
    private func band(grip: RangeGrip, width: CGFloat) -> some View {
        let (from, to) = grip.edges(width: width)
        let span: CGFloat = max(to - from, 4)
        let fadeFrom: CGFloat = x(Int(low) - Int(fadeLow), width: width)
        let fadeTo: CGFloat = x(Int(high) + 1 + Int(fadeHigh), width: width)
        // Its lane, so every range reads as its own.
        RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.dim.opacity(GoKeys.wash))
        Rectangle()
            .fill(LinearGradient(colors: [pad.base.opacity(0), pad.base], startPoint: .leading, endPoint: .trailing))
            .frame(width: max(from - fadeFrom, 0))
            .offset(x: fadeFrom)
        Rectangle()
            .fill(LinearGradient(colors: [pad.base, pad.base.opacity(0)], startPoint: .leading, endPoint: .trailing))
            .frame(width: max(fadeTo - to, 0))
            .offset(x: to)
        RoundedRectangle(cornerRadius: GoKeys.radius).fill(pad.base)
            .frame(width: span)
            .offset(x: from)
        GripMarks(color: pad.dim)
            .frame(width: span)
            .offset(x: from)
        Text(text).goKeys(.readout, color: pad.text)
            .lineLimit(1)
            .fixedSize()
            .padding(.horizontal, GoKeys.gap)
            .frame(width: span, height: height, alignment: .leading)
            .clipped()
            .offset(x: from)
            .allowsHitTesting(false)
    }

    /// Out of play: either side of `within`, shaded.
    @ViewBuilder
    private func shade(_ within: (low: Int, high: Int), width: CGFloat) -> some View {
        let left: CGFloat = x(within.low, width: width)
        let right: CGFloat = x(within.high + 1, width: width)
        GoKeys.panel.opacity(Self.shaded).frame(width: max(left, 0))
        GoKeys.panel.opacity(Self.shaded).frame(width: max(width - right, 0)).offset(x: right)
    }

    /// Drags an end or the band; a tap picks (a drag has picked already).
    private func drag(grip: RangeGrip, width: CGFloat) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .updating($dragging) { gesture, dragging, _ in
                guard let step = grip.step(from: gesture.startLocation.x, to: gesture.location.x, width: width, held: dragging) else { return }
                dragging = step
                let ends = grip.ends(step.grip, at: step.at, low: grip.low, high: grip.high)
                change(ends.low, ends.high)
            }
            .onEnded { _ in tap() }
    }
}
