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
    /// A section shown, that closes.
    static let closes = "chevron.up"
    /// The effects: their window, card and blocks.
    static let effects = "wand.and.rays"
    /// A part, the keyboard.
    static let keyboard = "pianokeys"
    /// Presets.
    static let presets = "square.stack"
    /// The person's own presets.
    static let yourPresets = "person"
    /// The app's sound presets.
    static let soundPresets = "waveform"
    /// The app's backing tracks: loops to play over.
    static let backingTracks = "repeat"
    /// The app's presets not published yet.
    static let drafts = "pencil.line"
    /// The keyboard's own controls, and its Effect 3.
    static let keyboardEffect = "dial.medium"
    /// The tempo.
    static let tempo = "metronome"
    /// The P-6, a sampler of pads: its card in Devices.
    static let p6 = "square.grid.2x2"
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
    /// A clip that plays once, then stops its part: an ending (a stop's
    /// square).
    static let onceThenStop = "1.square"
    /// Add: a part.
    static let add = "plus"
    /// Settings: Edit on a narrow lane.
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
    /// A sound's layers, and their editor.
    static let layers = "square.3.layers.3d"
    /// A drum kit, and its editor.
    static let kit = "square.grid.3x3"
    /// A tag in the tree.
    static let tag = "tag"
    /// What the app is: About.
    static let about = "info.circle"
    /// A menu's value, that opens its choices.
    static let menu = "chevron.up.chevron.down"
    /// Clears a search.
    static let clear = "xmark.circle.fill"
    /// What a block moves, at its foot.
    static let moves = "arrow.turn.down.right"
    /// A curve that couldn't be drawn.
    static let curve = "chart.line.uptrend.xyaxis"
    /// A favourite: the star, filled while it's one; Favourites.
    static func favourite(_ on: Bool) -> String { on ? "star.fill" : favourites }
    static let favourites = "star"
    // The voice diagram's blocks.
    /// Wave.
    static let wave = "waveform"
    /// Pitch.
    static let pitch = "arrow.up.and.down"
    /// Filter.
    static let filter = "line.3.horizontal.decrease"
    /// An LFO.
    static let lfo = "point.topleft.down.to.point.bottomright.curvepath"
    /// The step LFO.
    static let stepLFO = "chart.bar"
    /// The mix of layers.
    static let mix = "arrow.triangle.merge"
    /// Modulation: the red pad.
    static let modulation = "hand.point.up.left"
    /// The chorus.
    static let chorus = "water.waves"
    /// The reverb.
    static let reverb = "dot.radiowaves.right"
    /// All sounds, in the sidebar.
    static let allSounds = "music.note.list"
    /// Recent sounds.
    static let recent = "clock"
}
