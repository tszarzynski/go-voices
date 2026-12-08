import App
import SwiftUI

#if os(macOS)
/// The looper: a P-6 on USB records its granular notes, and each track
/// plays them back on its GO:KEYS part. A prototype for the phone app.
struct LooperWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "looper"

    private var looper: LooperView { view.looper }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.gap * 2) {
            header
            VStack(spacing: GoKeys.gap) {
                ForEach(Array(looper.tracks.enumerated()), id: \.offset) { index, track in
                    TrackRow(
                        index: UInt8(index),
                        track: track,
                        sound: view.layout.zones.first { $0.part == UInt8(index) }?.sound,
                        selected: looper.selected == UInt8(index),
                        send: { send(.loop($0)) }
                    )
                }
            }
            Spacer(minLength: 0)
        }
        .padding(GoKeys.gap * 2)
        .frame(minWidth: 620, minHeight: 420)
        .background(GoKeys.panel)
    }

    private var header: some View {
        HStack(spacing: GoKeys.gap * 2) {
            Text(transport).goKeys(.title)
            Spacer()
            Stepper(
                onIncrement: { send(.loop(.setDelay(looper.delayMs &+ 1))) },
                onDecrement: { send(.loop(.setDelay(looper.delayMs > 0 ? looper.delayMs - 1 : 0))) }
            ) {
                Text("Bluetooth delay \(looper.delayMs) ms").goKeys(.detail)
            }
            .fixedSize()
        }
    }

    private var transport: String {
        guard looper.connected else { return "No P-6" }
        return looper.playing ? "P-6 playing · \(looper.bpm) bpm" : "P-6 stopped · \(looper.bpm) bpm"
    }
}

/// A track: its part and sound, what it's doing, and its buttons. Tapping
/// the row selects it: the P-6 plays its part live and records there.
private struct TrackRow: View {
    let index: UInt8
    let track: TrackView
    let sound: String?
    let selected: Bool
    let send: (LoopEvent) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Button {
                send(.select(selected ? nil : index))
            } label: {
                HStack(spacing: GoKeys.gap) {
                    Text("\(index + 1)").goKeys(.readout)
                    Text(sound ?? "Part \(index + 1)").goKeys(.name).lineLimit(1)
                    Spacer()
                    Text(state).goKeys(.label)
                }
                .frame(maxWidth: .infinity)
            }
            .buttonStyle(FlatButtonStyle(on: selected))
            .help(selected ? "Playing the P-6 live; click to stop" : "Play the P-6 live on this part, and record here")

            Button("\(track.bars) bar\(track.bars == 1 ? "" : "s")") {
                send(.setBars(track: index, bars: Self.next(after: track.bars)))
            }
            .buttonStyle(FlatButtonStyle())
            .disabled(track.state == .recording)
            .help("The loop's length for its next recording")

            Button(recordLabel) { send(.record(index)) }
                .buttonStyle(FlatButtonStyle(on: track.state == .armed || track.state == .recording))
                .help("Record from the next bar; again to cancel")
            Button("Mute") { send(.mute(index)) }
                .buttonStyle(FlatButtonStyle(on: track.muted))
                .disabled(track.state == .empty)
            Button("Clear") { send(.clear(index)) }
                .buttonStyle(FlatButtonStyle())
                .disabled(track.state == .empty)
        }
    }

    private var state: String {
        switch track.state {
        case .empty: "Empty"
        case .armed: "Next bar"
        case .recording: "Recording"
        case .playing: track.muted ? "Muted" : "Playing"
        }
    }

    private var recordLabel: String {
        track.state == .armed || track.state == .recording ? "Cancel" : "Record"
    }

    private static func next(after bars: UInt8) -> UInt8 {
        let lengths: [UInt8] = [1, 2, 4, 8]
        let index = lengths.firstIndex(of: bars).map { ($0 + 1) % lengths.count } ?? 0
        return lengths[index]
    }
}
#endif
