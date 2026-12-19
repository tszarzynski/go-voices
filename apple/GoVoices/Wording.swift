import App
import Foundation

/// The shell's words for what the core sends as values: errors, states and
/// hints. The core works in values; the chrome is worded here.
enum Wording {
    /// What the app is, in one line: About leads with it.
    static let tagline = "Browse, arrange and shape the sounds and effects of a Roland GO:KEYS."
    /// Where its code and its full acknowledgements are.
    static let repository = "https://github.com/tszarzynski/go-voices"
    /// The user guide, the docs site.
    static let guide = "https://tszarzynski.github.io/go-voices/"
    /// The app's name.
    static let appName = "Go:Voices"

    /// The settings kept are a newer Go:Voices's: nothing changed is kept.
    static let keptByNewer = "These settings were saved by a newer Go:Voices. Changes won't be kept."
    /// The keyboard: its button, its sheet, its menu.
    static let keyboard = "Keyboard"
    /// The sheet for both: the GO:KEYS and the P-6.
    static let devices = "Devices"
    /// Beside a preset that came with the app but isn't published yet.
    static let draft = "Draft"

    /// About's own words.
    enum About {
        static let credits = "Credits"
        static let userGuide = "User Guide"
        static let source = "Source"
        static let experimental = "Experimental"
        /// Credits' state, for VoiceOver.
        static func shown(_ shown: Bool) -> String { shown ? "Shown" : "Hidden" }
    }

    /// The sidebar's headings, over its places.
    enum Tree {
        static let presets = "Presets"
        static let banks = "Banks"
        static let tags = "Tags"
    }

    /// The windows' names, in their title bars and wherever they're
    /// opened from.
    enum Window {
        static let effects = "Effects"
        static let layers = "Layers"
        static let kit = "Drum Kit"
        static let looper = "Looper"
        static let layersEditor = "Layers Editor"
        static let kitEditor = "Drum Kit Editor"
        /// The editor window's name before it knows which it is.
        static let editor = "Editor"
        static let about = "About Go:Voices"
    }

    /// The menu bar's own items and menus.
    enum MenuBar {
        /// Opens the guide on the web.
        static let help = "Go:Voices Help"
        static let newPreset = "New Preset"
        static let savePreset = "Save Preset"
        /// It asks for a name.
        static let saveAsNewPreset = "Save as New Preset…"
        static let searchSounds = "Search Sounds"
        static let part = "Part"
        static let previousSound = "Previous Sound"
        static let nextSound = "Next Sound"
        static let editPart = "Edit Part"
        static let textSize = "Text Size"
        /// The smaller text size (⌘−).
        static let smaller = "Smaller"
        /// The bigger text size (⌘=).
        static let bigger = "Bigger"
        static let theme = "Theme"

        /// A part, with what it plays: "Part 1 — Grand Piano"; the title
        /// alone while it plays nothing.
        static func part(_ title: String, sound: String?) -> String {
            sound.map { "\(title) — \($0)" } ?? title
        }
    }

    /// The menus' items: one word for each thing done, the same in every
    /// menu.
    enum Item {
        static let edit = "Edit"
        static let rename = "Rename…"
        static let duplicate = "Duplicate"
        static let copyTo = "Copy to"
        static let paste = "Paste"
        static let reset = "Reset"
        /// Takes it out of the song: a part, a route.
        static let remove = "Remove"
        /// Gone for good: a preset, a clip.
        static let delete = "Delete"
        static let on = "On"
        static let mute = "Mute"
        static let solo = "Solo"
        static let midiOnly = "MIDI Only"
        static let arm = "Arm"
        static let overdub = "Overdub"
        static let playOnce = "Play Once"
        static let thenStop = "Then Stop"
        static let fromSound = "From Sound"
        /// Every note on every part, now.
        static let stopSound = "Stop Sound"
        static let new = "New"
        static let search = "Search"
        static let moreLikeThis = "More Like This"
        static let addPart = "Add part"
        static let done = "Done"
        static let save = "Save"
        static let cancel = "Cancel"
        static let undo = "Undo"
        static let redo = "Redo"

        /// Undo, saying what it takes back: "Undo Pick Sound".
        static func undo(_ step: String?) -> String {
            step.map { "\(undo) \($0)" } ?? undo
        }

        /// Redo, saying what it does again.
        static func redo(_ step: String?) -> String {
            step.map { "\(redo) \($0)" } ?? redo
        }
    }

    #if os(macOS)
    /// "Click" on the Mac, "Tap" elsewhere.
    static let tap = "Click"
    /// "Double-click" on the Mac, "Double-tap" elsewhere.
    static let doubleTap = "Double-click"
    /// How to see a control's tooltip.
    static let hover = "Hover over a knob"
    /// How to open a context menu, mid-sentence.
    static let menu = "right-click"
    /// The same, starting a sentence.
    static let menuFirst = "Right-click"
    /// "clicking", mid-sentence.
    static let tapping = "clicking"
    #else
    static let tap = "Tap"
    static let doubleTap = "Double-tap"
    static let hover = "With a trackpad, hover over a knob"
    static let menu = "touch and hold"
    static let menuFirst = "Touch and hold"
    static let tapping = "tapping"
    #endif

    /// On the Mac, how the keys step through the list; the clause is empty
    /// elsewhere, where there are none.
    static var steps: String {
        #if os(macOS)
        "; ↑ and ↓ step through them"
        #else
        ""
        #endif
    }

    /// A part's sound by name, or a dash while it plays nothing (the core
    /// sends none).
    static func sound(_ name: String?) -> String { name ?? "—" }

    /// `Channel 4`.
    static func channel(_ channel: UInt8) -> String { "Channel \(channel)" }

    /// A length in bars: `1 bar`, `2 bars`.
    static func bars(_ bars: Int) -> String { bars == 1 ? "1 bar" : "\(bars) bars" }
    /// A part's or layer's number, in square brackets, from its index:
    /// "[2]" for 1.
    static func number(_ index: Int) -> String { "[\(index + 1)]" }
    /// A tempo, in beats a minute.
    static func bpm(_ bpm: UInt32) -> String { "\(bpm) BPM" }

    /// A Reset pad's how: what it puts back is its tooltip's first line.
    static var resetThem: String { "\(tap) to reset them." }
    /// A choice's how.
    static var choose: String { "\(tap) to choose." }
    /// An off switch's how.
    static var switchOn: String { "\(tap) to switch it on." }

    /// A Reset pad's tooltip with nothing to put back.
    static let nothingChanged = "Nothing's changed yet."

    /// A switch's or a sound's state, off.
    static let off = "Off"
    /// Said of a setting or block changed from the sound's.
    static let changed = "Changed"

    /// Under the step LFO's bars, and in their tooltip.
    static var drawSteps: String {
        "\(tap) or drag across the steps to draw them"
    }

    static var risingStepsHint: String {
        "\(tap) or drag across the steps to draw them: the higher, the more."
    }

    static var stepsHint: String {
        "\(tap) or drag across the steps to draw them: above the line raises a step, below lowers it."
    }

    /// Opens the keyboards sheet, from where there's nothing to show
    /// without one.
    static let connect = "Connect keyboard"

    static let channelHint = "The keyboard listens on channel 1 unless its settings were changed."
    static let stopAllHint = "For notes that keep sounding: stops every part at once. An effect's echoes may still fade out."

    /// What to say while no keyboard is listed.
    static var devicesHint: String {
        #if os(macOS)
        "Switch on your keyboard, or connect it with a USB cable."
        #else
        "Pair your keyboard below, or connect it with a USB cable."
        #endif
    }

    /// The Bluetooth section's hint and button: the system pairs, on Apple
    /// platforms.
    static var bluetoothHint: String {
        #if os(macOS)
        "Pair in Audio MIDI Setup: Window › Show MIDI Studio › Configure Bluetooth."
        #else
        "Pair a Bluetooth MIDI keyboard once; after that it connects by itself."
        #endif
    }

    static var bluetoothAction: String {
        #if os(macOS)
        "Open MIDI Setup"
        #else
        "Pair keyboard…"
        #endif
    }
}

extension MidiError {
    /// What to tell the person.
    var message: String {
        switch self {
        case .notFound: "Device not found"
        case .notResponding: "Not responding"
        case .notMidi: "No MIDI from this device"
        case .disconnected: "Disconnected while connecting"
        case .pairingFailed: "Pairing failed"
        case .bluetoothOff: "Turn on Bluetooth"
        case .permissionDenied: "Allow Bluetooth access"
        case .unsupported: "Bluetooth isn't available"
        case .busy: "Disconnect the other device first"
        case let .other(message): message
        }
    }
}

extension LayersStatus {
    var message: String {
        switch self {
        case .notConnected: "This sound's layers are read from the keyboard"
        case .reading: "Reading the sound from the keyboard…"
        case .failed: "The keyboard didn't send it all back. Pick the sound again to try again."
        }
    }
}

extension Tab {
    var label: String {
        switch self {
        // How you play the part, kept with it; the sound's layers, reset
        // with each new sound; what's changed of both.
        case .part: "Part"
        case .layers: Wording.Window.layers
        case .changed: "Changes"
        }
    }

    /// Its name for a part playing a drum kit: Layers is its Kit tab.
    func label(kit: Bool) -> String {
        kit && self == .layers ? Wording.Window.kit : label
    }

    /// Its tooltip, for a part playing a drum kit.
    func help(kit: Bool) -> String {
        kit && self == .layers
            ? "Drum Kit: each key's drum, its waves, pitch, filter and amp, edited in the Drum Kit Editor. Reset when you pick another sound."
            : help
    }

    /// Reset's name, for a part playing a drum kit.
    func resetLabel(kit: Bool) -> String {
        kit && self == .layers ? "Reset Drum Kit" : resetLabel
    }

    /// What the tab holds, for its tooltip.
    var help: String {
        switch self {
        case .part: "Part: how you play this part. Level, play, mono and glide, tuning, offsets and effect sends. Kept when you pick another sound; From sound leaves a setting to the sound."
        case .layers: "Layers (Roland's tones): each layer's own path, wave to amp, and what moves it; how they mix and the keys each plays, and the modulation (the red pad). Reset when you pick another sound."
        case .changed: "Changes: every setting you've changed, of the part and of its sound's layers, with its value and a button to put it back. Reset Changes puts back all of them."
        }
    }

    /// The editor's Reset, named for what it puts back in this tab.
    var resetLabel: String {
        switch self {
        case .part: "Reset Part"
        case .layers: "Reset Layers"
        case .changed: "Reset Changes"
        }
    }

    /// What Reset puts back in this tab, for its tooltip.
    var resetHelp: String {
        switch self {
        case .part: "Puts this part's settings back to their defaults: level, pan, octave, mono and glide, tuning, offsets and sends. Its sound, layers and keys stay."
        case .layers: "Puts all four layers, the mix and the modulation back as the sound was made."
        case .changed: "Puts back everything listed: the part's settings and its layers."
        }
    }
}

extension DeviceView {
    /// How it's attached, or where its connection is.
    var detail: String {
        switch state {
        case .connected: "Connected"
        case .connecting: "Connecting…"
        case .disconnected:
            switch transport {
            case .usb: "USB"
            case .bluetooth: "Bluetooth"
            case .virtual: "Virtual"
            case .other: "MIDI"
            }
        }
    }

    /// What toggling it does.
    var action: String {
        switch state {
        case .connected: "Disconnect"
        case .connecting: "Cancel"
        case .disconnected: "Connect"
        }
    }
}

extension PasteView {
    /// `Layer 2 of JUNO Piano 1`.
    var label: String { "Layer \(layer + 1) of \(sound ?? "this sound")" }
}
