/// The app's symbols: each thing drawn with one, the same symbol wherever
/// it's shown.
enum Symbol {
    /// A part's or track's Mute: the speaker, struck through while muted.
    static func mute(_ muted: Bool) -> String { muted ? "speaker.slash.fill" : "speaker.wave.2.fill" }
    /// Solo: headphones, as on a mixer.
    static let solo = "headphones"
    /// MIDI Only: the cable.
    static let midiOnly = "cable.connector"
    /// A layer's switch.
    static let power = "power"
    /// Back, and the wave before.
    static let back = "chevron.left"
    /// The next wave; a closed group in a list.
    static let forward = "chevron.right"
    /// A menu's value that opens.
    static let opens = "chevron.down"
    /// The effects: their window, card and blocks.
    static let effects = "wand.and.rays"
    /// A part, the keyboard.
    static let keyboard = "pianokeys"
    /// Presets.
    static let presets = "square.stack"
    /// The keyboard's own controls, and its Effect 3.
    static let keyboardEffect = "dial.medium"
    /// The tempo.
    static let tempo = "metronome"
    /// Connecting a keyboard.
    static let connect = "link"
    /// The keyboard's output.
    static let output = "speaker.wave.2"
    /// Plays: a scene, a clip.
    static let play = "play.fill"
    /// Stop.
    static let stop = "stop.fill"
    // The looper's, as DAWs draw them: plain glyphs, the round button
    // their circle.
    /// Record, and a recording clip.
    static let record = "circle.fill"
    /// Arm: what it hears is recorded.
    static let arm = "dot.radiowaves.left.and.right"
    /// Overdub: adds to the playing clip (Ableton's plus).
    static let overdub = "plus"
    /// Capture MIDI: an arrow down to a line, taking in what was played.
    static let capture = "arrow.down.to.line"
    /// A clip that plays once.
    static let once = "1.circle"
    /// Add: a part.
    static let add = "plus"
    /// Settings to open: the looper's timing.
    static let settings = "slider.horizontal.3"
    /// Put back: a changed setting.
    static let reset = "arrow.uturn.backward"
    /// A link out of the app.
    static let link = "arrow.up.right"
    /// Search.
    static let search = "magnifyingglass"
    /// Dismiss.
    static let close = "xmark"
    /// Something went wrong.
    static let warning = "exclamationmark.triangle.fill"
}
