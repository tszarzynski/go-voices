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
    static let keptPutAside = "Your settings couldn't be read, so the app started fresh. The old copy is kept."
    static let keptFromBackup = "Your settings couldn't be read, so the app opened its latest backup of them. The unreadable copy is kept."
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
        static func version(_ version: String) -> String { "Version \(version)" }
        /// A version or build the bundle doesn't say.
        static let unknown = "–"
        static var guideTip: String { tip("The full guide, with pictures, on the web.", guide) }
        static let fullAcknowledgements = "Full acknowledgements"
        static let inTheReadme = "in the README"
        static let trademarks = "Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. Go:Voices isn't affiliated with or endorsed by Roland."
        static let externalMidi = "External MIDI device"
        static func externalMidiTip(_ on: Bool) -> String {
            tip("\(externalMidi): \(on ? "on" : "off"). Still being tried: it may change. Tested with the Roland P-6, the only one it works with so far.",
                "\(Wording.tap) to switch it \(on ? "off" : "on").")
        }
        static let externalMidiHint = "Lets a Roland P-6 on USB control the \(Window.looper): it starts and stops playback and sets the tempo, and its patterns play and record tracks. \(Wording.devices) shows whether it's connected."
    }

    /// What the Mac's MIDI says of a device, before the core words it.
    enum Midi {
        /// A device without a name of its own.
        static let device = "MIDI device"
        static let cantReceive = "This device can't receive sounds"
        static func couldntConnect(_ status: Int32) -> String { "Couldn't connect (\(status))" }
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
        /// Paste and what's copied, "Paste Layer 2"; Paste alone with
        /// nothing copied.
        static func paste(_ copied: String) -> String { copied.isEmpty ? paste : "\(paste) \(copied)" }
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

    /// What VoiceOver reads of a thing, its parts in order, the empty ones
    /// left out: "Saw, 16', Changed".
    static func list(_ parts: [String]) -> String {
        parts.filter { !$0.isEmpty }.joined(separator: ", ")
    }

    /// A range of keys or velocities: "1–127".
    static func range(_ low: some CustomStringConvertible, _ high: some CustomStringConvertible) -> String {
        "\(low)–\(high)"
    }

    /// Under the step LFO's bars, and in their tooltip.
    static var drawSteps: String {
        "\(tap) or drag across the steps to draw them"
    }

    /// The step bars' tooltip for an effect's steps: how to draw them,
    /// then what they do.
    static func drawSteps(_ about: String) -> String { "\(drawSteps). \(about)" }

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

    /// The View menu's looks and text sizes.
    enum Appearance {
        static let red = "Red"
        static let dark = "Dark"
        static let compact = "Compact"
        static let comfortable = "Comfortable"
    }

    /// A velocity curve's name: 0 Fixed, 1–7 Roland's.
    static func velocityCurve(_ curve: Int) -> String {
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

    /// Controls' words: knobs, choices, favourites, notices.
    enum Controls {
        static let favourite = "Favourite"
        static let dismiss = "Dismiss"
        static let clearSearch = "Clear search"
        /// Beside a preset changed since it was saved.
        static let edited = "Edited"
        /// Undo beside a notice.
        static let undoNoticeHint = "Brings back what was replaced (⌘Z)."
        /// A favourite star's tooltip.
        static func favouriteTip(_ on: Bool) -> String {
            on
                ? tip("In Favourites.", "\(Wording.tap) to take it out.")
                : tip("Not in Favourites.", "\(Wording.tap) to keep it there.")
        }
        /// A choice's tooltip, without help of its own.
        static func choiceTip(_ label: String) -> String { tip("\(label).", Wording.choose) }
        /// A knob's how: left to the sound (`isSound`), with From Sound in its menu, or neither.
        static func knobHow(isSound: Bool, fromSound: Bool) -> String {
            let drag = "Drag up or down to \(isSound ? "set your own" : "change it"), with ⇧ for finer; or \(Wording.tap.lowercased()) it and use ↑ and ↓. "
            let back = "\(Wording.doubleTap) to put it back"
            return drag + back + (!isSound && fromSound ? "; \(Wording.menu) for From Sound." : ".")
        }
        static var switchHow: String { "\(Wording.tap) to switch." }
        static var stepHow: String { "\(Wording.tap) − or + to step it." }
        /// Said of a control that does nothing as things are.
        static let inactive = "Does nothing with the settings as they are now."
        /// The empty list's Connect button.
        static var connectTip: String {
            tip("No keyboard is connected.", "\(Wording.tap) to open the keyboards: connect one or pair it.")
        }
    }

    /// A part's lane buttons: Mute, MIDI Only, Solo.
    enum Lane {
        static func muteTip(_ zone: ZoneView) -> String {
            zone.muted
                ? tip("\(Item.mute): on. \(zone.title) is silent, its level kept.", "\(Wording.tap), or press ⌥⌘\(zone.part + 1), to hear it again.")
                : tip("\(Item.mute): silences \(zone.title), its level kept.", "\(Wording.tap), or press ⌥⌘\(zone.part + 1).")
        }

        static func midiOnlyTip(_ zone: ZoneView) -> String {
            // Armed or not, a change the keys rule refuses says so, below.
            let settable = zone.midiOnly || zone.canMidiOnly
            return zone.armed && settable
                ? tip("\(Item.midiOnly): \(zone.midiOnly ? "on" : "off"), for after. Its track is armed in the Looper, so the keys play \(zone.title) for now, and MIDI on channel \(zone.part + 1) still does.", "\(Wording.tap) to change it for when the track's disarmed.")
                : zone.offTheKeys && settable
                ? tip("\(Item.midiOnly): \(zone.midiOnly ? "on" : "off"), for after. A track armed in the Looper has the keys, so they don't play \(zone.title) for now; MIDI on channel \(zone.part + 1) still does.", "\(Wording.tap) to change it for when that track's disarmed.")
                : zone.midiOnly
                ? tip("\(Item.midiOnly): on. \(zone.title) plays only from MIDI on channel \(zone.part + 1), not the keys.", "\(Wording.tap) to play it from the keys again.")
                : zone.canMidiOnly
                    ? tip("\(Item.midiOnly): plays \(zone.title) only from MIDI on channel \(zone.part + 1), from Live, say, while the keys play the other parts.", "\(Wording.tap) to take it off the keys.")
                    : tip("\(Item.midiOnly): \(zone.title) is the only part the keys play, so it stays on them.", "Put another part on the keys first.")
        }

        static func soloTip(_ zone: ZoneView) -> String {
            zone.soloed
                ? tip("\(Item.solo): on. Only \(zone.title) is heard.", "\(Wording.tap) to hear every part again.")
                : tip("\(Item.solo): hear \(zone.title) alone.", "\(Wording.tap) to silence every other part; \(Wording.tap.lowercased()) again to hear them.")
        }
    }

    /// The Layers tab and editor window: blocks, layers, waves, steps,
    /// ranges, modulation.
    enum Layers {
        /// A pair of layers' heading: "1 & 2 · Separate".
        static func pair(_ layers: [some BinaryInteger], _ label: String) -> String {
            "\(layers.map { String($0 + 1) }.joined(separator: " & ")) · \(label)"
        }
        /// A layer's pad in the modulation table: "2 · Saw".
        static func follow(_ layer: some BinaryInteger, _ name: String) -> String { "\(layer + 1) · \(name)" }
        /// A layer and its wave, for a tooltip: "Layer 2 (Saw)".
        static func followWhat(_ label: String, wave: String) -> String { "\(label) (\(wave))" }
        /// A layer card's value to VoiceOver: its wave and where it is.
        static func card(_ wave: String, _ detail: String) -> String { Wording.list([wave, detail]) }
        static func blockTip(_ name: String, about: String, wholeSound: Bool) -> String {
            let scope = wholeSound ? "it for the whole sound" : "it on the layer selected, or every one with All"
            return tip("\(name): \(about).", "\(Wording.tap) to show its settings below; \(Wording.menu) to reset \(scope).")
        }
        static var resetTip: String { tip("Puts every layer back as the sound had it.", Wording.resetThem) }
        /// An editor window's button: `window`, its name.
        static func openWindowTip(_ window: some StringProtocol) -> String {
            tip("\(window): a window to keep open beside this one while you play.", "\(Wording.tap), or press ⌘L, to open it.")
        }
        static let steps = "Steps"
        static func step(_ index: Int) -> String { "Step \(index + 1)" }
        /// The step graph's what: the step LFO's, or an effect's (`about`).
        static func stepsTip(about: String) -> String {
            about.isEmpty
                ? "The step LFO's 16 steps. An LFO plays them when its wave is Step; how far they move the pitch, filter … is its depth."
                : "The 16 steps, played at the rate. \(about)"
        }
        static let waveform = "Waveform"
        static let waves = "Waves"
        static let previousWave = "Previous wave"
        static let nextWave = "Next wave"
        static let choose = "Choose…"
        static var previousWaveTip: String { tip("The wave before, in the list.", "\(Wording.tap) to use it.") }
        static var nextWaveTip: String { tip("The next wave, in the list.", "\(Wording.tap) to use it.") }
        static var chooseTip: String {
            tip("Every wave the keyboard has.", "\(Wording.tap) to search them by name and choose one.")
        }
        static let ranges = "Layers' ranges"
        static let partlyApart = "Plays as Separate where only one of them sounds"
        static let velocity = "Velocity"
        static func offTip(_ layer: String) -> String { tip("\(layer) is off.", Wording.switchOn) }
        static func keysTip(_ layer: String) -> String {
            tip("The keys \(layer) plays. Shaded keys are outside the part's: no layer sounds there.",
                "Drag an end, or the middle to move both. \(Wording.doubleTap) to put them back.")
        }
        static func velocityTip(_ layer: String, velocityLayers: Bool) -> String {
            tip(velocityLayers
                ? "How hard you play for \(layer) to sound."
                : "Velocities count only with Velocity layers On, in Combining below.",
                "Drag an end, or the middle to move both.")
        }
        static let addRoute = "Add Route"
        static var addRouteTip: String {
            tip("Another route of the sound's own: velocity, key position, an LFO, an envelope or a pedal moving what you choose.", "\(Wording.tap) to add one.")
        }
        static var removeRouteTip: String {
            tip("Takes this route away: nothing drives it and it moves nothing.", "\(Wording.tap) to remove it.")
        }
        static let from = "From"
        static let target = "Target"
        static let amount = "Amount"
        static func layer(_ index: Int) -> String { "Layer \(index + 1)" }
        static let following = "Following"
        /// A layer's wave that doesn't play, on its Following pad.
        static let notPlaying = "off"
        static func followTip(_ what: String, on: Bool) -> String {
            on
                ? tip("\(what) follows the red pad: pressing it moves this layer.", "\(Wording.tap) so it ignores it.")
                : tip("\(what) ignores the red pad.", "\(Wording.tap) so it follows it.")
        }
        static func follows(_ on: Bool) -> String { on ? "Follows the modulation" : "Ignores the modulation" }
        static func cardTip(_ layer: String) -> String {
            tip("\(layer): its own wave, pitch, filter, amp, LFOs and keys.",
                "\(Wording.tap) to show it below. \(Wording.menuFirst) to copy, paste or reset it.")
        }
        static func switchAction(_ on: Bool) -> String { on ? "Switch off" : "Switch on" }
        static func on(_ layer: String) -> String { "\(layer) on" }
        static func soloLabel(_ layer: String, soloed: Bool) -> String {
            soloed ? "Stop playing \(layer) alone" : "Play \(layer) alone"
        }
        static func copy(_ what: String) -> String { "Copy \(what)" }
        static func powerTip(_ layer: String, on: Bool, soloed: Bool) -> String {
            if soloed && !on { return tip("\(layer) is off, but plays while soloed.", Wording.switchOn) }
            return on
                ? tip("\(layer) is on: it sounds.", "\(Wording.tap) to switch it off.")
                : tip("\(layer) is off: it's silent.", Wording.switchOn)
        }
        static func soloTip(_ layer: String, soloed: Bool) -> String {
            soloed
                ? tip("\(layer) plays alone.", "\(Wording.tap) to play every layer again.")
                : tip("Solo: hear \(layer) alone, without changing the sound.", "\(Wording.tap) to play it alone.")
        }
        static let all = "All"
        static let everyLayer = "every layer"
        static let allLayers = "All layers"
        static func allTip(_ on: Bool) -> String {
            tip("Every playing layer at once: a knob moves each by the same amount, a choice sets each alike; a setting that differs says varies.",
                on ? "\(Wording.tap) a layer to edit it alone." : "\(Wording.tap) to edit them all.")
        }
    }

    /// The Drum Kit editor.
    enum Kit {
        static func notAKit(_ sound: String?) -> String {
            "\(Wording.sound(sound)) isn't a drum kit. Pick a kit for this part to edit its drums here."
        }
        static let followKeys = "Follow Keys"
        static func followKeysTip(_ on: Bool) -> String {
            tip(on ? "Follow Keys: on, a key hit on the keyboard is shown." : "Follow Keys: off, the key shown stays while you play.",
                on ? "\(Wording.tap) to keep the key shown." : "\(Wording.tap) to show each key you hit.")
        }
        /// What Compare plays as it was.
        static let compared = "the kit"
        static var resetTip: String { tip("Puts every key back as the kit had it.", Wording.resetThem) }
        static func reset(_ key: String) -> String { "Reset \(key)" }
        static var copyTip: String {
            tip("Copies this key whole: its waves, envelopes, filter and name.", "\(Wording.tap) to copy it, then paste it on another key, in this kit or another.")
        }
        static func paste(_ copied: String) -> String { Item.paste(copied) }
        static func paste(_ copied: String, on key: String) -> String {
            copied.isEmpty ? Item.paste : "\(Item.paste) \(copied) on \(key)"
        }
        static func pasteTip(_ copied: String) -> String {
            tip(copied.isEmpty ? "Copy a key first." : "Makes this key \(copied), as copied. Reset puts it back.", "\(Wording.tap) to paste it here.")
        }
        static var resetKeyTip: String { tip("Puts this key back as the kit had it.", "\(Wording.tap) to reset it.") }
        /// A card's or key's title, marked while changed.
        static func edited(_ title: String, _ edited: Bool, spaced: Bool = true) -> String {
            edited ? (spaced ? "\(title) · edited" : "\(title)·") : title
        }
        static let reading = "Reading the rest of the kit…"
        static func keySummary(_ key: String, drum: String?, choke: UInt8) -> String {
            guard let drum else { return "\(key): no drum." }
            return "\(key): \(drum)." + (choke > 0 ? " Choke group \(choke)." : "")
        }
        static func keyTip(_ summary: String) -> String {
            tip(summary, "\(Wording.tap) to show it, or hit it on the keyboard. \(Wording.menuFirst) to copy, paste or reset it.")
        }
    }

    /// The GO:KEYS and the P-6, by name.
    static let goKeys = "GO:KEYS"
    static let p6 = "P-6"

    /// The Looper's window.
    enum Looper {
        static let keepsAwake = "The Looper's clock is running."
        static let controlled = "Playback controlled by \(p6)"
        static let renameClip = "Rename Clip"
        static let renameClipMessage = "Shown in its slot. Empty for none."
        static let renameScene = "Rename Scene"
        static let renameSceneMessage = "Empty for its number."
        static func scene(_ index: Int) -> String { "Scene \(index + 1)" }
        static let granular = "Granular"
        static let click = "Click"
        static let launch = "Launch"
        static let scenes = "Scenes"
        static let stopClips = "Stop Clips"
        static let noPart = "No part"
        static let source = "Source"
        static let length = "Length"
        static let anyLength = "Any length"
        static let anyLengthItem = "Any Length (Press Record to End)"
        static let halfBar = "½ bar"
        static let quantise = "Quantise"
        static let undoQuantise = "Undo Quantise"
        static let double = "Double"
        static let recordAgain = "Record Again"
        static func state(playing: Bool) -> String { playing ? "Playing" : "Stopped" }
        /// Play's name: what it does.
        static func play(_ playing: Bool) -> String { playing ? "Stop" : "Play" }
        static func keysSource(_ part: UInt8) -> String { "\(goKeys), part \(number(Int(part)))" }
        /// A track's source, if there's a choice of one, and length:
        /// "From P-6 · Any length", "4-bar loops".
        static func settings(fromKeys: Bool?, length: UInt8) -> String {
            let loops = length == 0 ? anyLength : "\(length)-bar loops"
            return fromKeys.map { "From \($0 ? goKeys : p6) · \(loops)" } ?? loops
        }

        static func granularTip(_ on: Bool, connected: Bool) -> String {
            tip(on ? "Granular: on. The P-6's own granular sound is heard." : "Granular: off. The P-6's own granular sound is silent; its notes still play the armed track.",
                connected ? "\(Wording.tap) to switch it \(on ? "off" : "on"). Arming a track for the P-6 switches it off." : "Connect the P-6 first.")
        }
        static func playTip(_ on: Bool, external: Bool) -> String {
            tip(on ? "Playing, at the keyboard's tempo." : "Plays the loops, at the keyboard's tempo." + (external ? " A P-6 connected leads instead." : ""),
                "\(Wording.tap), or press Space, to \(on ? "stop" : "start").")
        }
        static var tempoTip: String {
            tip("Tempo: the keyboard's, as in Devices, for the loops and its effects.", "\(Wording.tap) − or + for a beat a minute slower or faster.")
        }
        static func clickTip(_ on: Bool) -> String {
            tip(on ? "Click: on. Each beat ticks on the Mac while the loops play, louder on a bar's first." : "Click: off. A tick on the Mac each beat, to play in time with.",
                "\(Wording.tap) to switch it \(on ? "off" : "on").")
        }
        static var launchTip: String {
            tip("When clips and scenes start: the next half bar, bar or two bars.", "\(Wording.tap) ½, 1 or 2.")
        }
        static func sceneTip(_ index: Int, title: String) -> String {
            tip("Scene \(index + 1)\(title.isEmpty ? "" : ", \(title)"): its clip on every track.",
                "\(Wording.tap), or press \(index + 1), to play them; tracks with none stop, unless all its clips are fills (play once and go back), which play over the rest. \(Wording.menuFirst) to rename it.")
        }
        static var stopClipsTip: String {
            tip("Stops every track.", "\(Wording.tap), or press ⇧S, to stop them at the next bar.")
        }
        static func trackTip(_ part: UInt8, armed: Bool, selected: Bool) -> String {
            tip("Part \(number(Int(part)))'s track" + (armed ? ": armed." : "."),
                (selected ? "\(Wording.tap), or press Esc, to deselect." : "\(Wording.tap) to select it: the keys act on it.")
                    + " \(Wording.menuFirst) for its source and length.")
        }
        static func recordTip(recording: Bool, cursor: Bool) -> String {
            if recording {
                return tip("Record: recording, or waiting for the next bar.", cursor
                    ? "\(Wording.tap), or press R, to end it at the next bar line and play it; pressed within a beat after one, it ends at that one. Before it starts, this cancels it."
                    : "\(Wording.tap), or press R, to end it at the next bar line and play it; before it starts, to cancel it.")
            }
            return cursor
                ? tip("Record: records into the slot under the cursor (the lighter one) from the next bar, over its clip if it has one, for its Length, or with Any length until you press Record again (up to 8 bars).",
                      "\(Wording.tap), or press R. ← → move the cursor.")
                : tip("Record: records into this part's first empty slot from the next bar, for its Length, or with Any length until you press Record again (up to 8 bars).",
                      "\(Wording.tap), or press R. \(Wording.menuFirst) the part for its source and length.")
        }
        static func armTip(armed: Bool, fromKeys: Bool) -> String {
            let does = fromKeys
                ? "\(Wording.tapping) an empty slot records its part on the GO:KEYS"
                : "the P-6 plays it live, and \(Wording.tapping) an empty slot records it"
            return armed
                ? tip("Arm: armed, so \(does).", "\(Wording.tap), or press A, to disarm it.")
                : tip("Arm: \(does). Arming it disarms the other parts with the same source.",
                      "\(Wording.tap), or press A. ⌘-\(Wording.tap.lowercased()), or ⇧A, to arm it as well as the others.")
        }
        static var captureTip: String {
            tip("Capture MIDI: makes a clip of what you just played, without pressing Record. It runs from the bar line your phrase began on (after a bar or more of silence) to the nearest bar line, up to 8 bars, goes in the slot under the cursor (or the first empty one) and plays straight away, in time.",
                "\(Wording.tap), or press C, just after the phrase.")
        }
        static var stopTip: String {
            tip("Stop: stops this part's clip at the next launch point; a recording ends at the next bar line and is kept.", "\(Wording.tap), or press S.")
        }
        static func muteTip(_ muted: Bool) -> String {
            muted
                ? tip("Mute: muted. Its clips keep running in time, unheard.", "\(Wording.tap), or press M, to hear it again.")
                : tip("Mute: silences this part's clips; they keep running in time.", "\(Wording.tap), or press M.")
        }
        static func overdubTip(_ overdubbing: Bool) -> String {
            overdubbing
                ? tip("Overdub: on. What you play is added to the playing clip, pass after pass.", "\(Wording.tap), or press O, to stop overdubbing.")
                : tip("Overdub: adds what you play on top of the playing clip, pass after pass; its length stays.", "\(Wording.tap), or press O. Only while a clip plays.")
        }
        /// A slot's tooltip: its clip, on a part armed or not, a P-6's clip
        /// ready for it to start.
        static func slotTip(_ clip: ClipView, armed: Bool, ready: Bool, p6: Bool) -> String {
            switch clip.state {
            case .empty where armed: tip("An empty slot, on an armed part.", "\(Wording.tap) to record here from the next bar.")
            case .empty: tip("An empty slot: its part isn't armed.", "\(Wording.tap) to stop the part, at the next bar; arm it to record here.")
            case .stopped where clip.playback == .stops: tip("A \(clip.bars)-bar ending: it plays once, then its part stops.", "\(Wording.tap) to play it from the next bar; \(Wording.menu) to make it go back to what played instead.")
            case .stopped where clip.playback != .loops: tip("A \(clip.bars)-bar one-shot: it plays once, then its part goes back to what it played.", "\(Wording.tap) to play it from the next bar. Press F, or \(Wording.menu), to make it loop.")
            case .stopped: tip((clip.name.isEmpty ? "" : "\(clip.name): ") + "a \(clip.bars)-bar loop.", "\(Wording.tap) to play it from the next bar. Press F, or \(Wording.menu), to make it play once; \(Wording.menu) to double or delete it.")
            case .queued: tip("Plays from the next launch point, as its line fills.", "\(Wording.menuFirst) to delete it.")
            case .armed: tip("Records once its line fills: at the next launch point, or the one after if that's under half of one away, to count in. A note played just before counts as on it.", "\(Wording.tap) to cancel.")
            case .recording: tip("Recording: the number is the bar it's on, of how many with a set length.", "\(Wording.tap), or press R, to end it at the next bar line and play it; S to end it and stop.")
            case .playing where clip.overdub: tip("Overdubbing: what you play is added on top.", "Press O, or \(Wording.menu), to stop overdubbing.")
            case .playing where ready: tip("Ready: plays from the top when \(p6 ? "the P-6 starts" : "you press Play").", "\(Wording.menuFirst) to stop it, overdub later, double or delete it.")
            case .playing where clip.playback == .stops: tip("Playing once, then its part stops.", "\(Wording.menuFirst) to make it go back to what played instead.")
            case .playing where clip.playback != .loops: tip("Playing once, then its part goes back to what it played.", "Press F, or \(Wording.menu), to keep it looping.")
            case .playing: tip("Playing \(clip.bars) bars.", "Press O, or \(Wording.menu), to overdub; D, or \(Wording.menu), to double it; \(Wording.menu) to record again or delete it.")
            case .ending: tip("Stops at the next bar.", "\(Wording.tap) to keep it playing.")
            }
        }
    }

    /// The Effects window.
    enum Effects {
        static let resetEffects = "Reset Effects"
        static func resetEffectsTip(_ edited: Bool) -> String {
            tip(edited
                ? "Effect 1, 2 and 3, the chorus, the reverb and Split or Chain back as the keyboard has them."
                : "Nothing changed: the effects are as the keyboard has them.",
                "Each part's effect and sends stay: Reset Part puts those back. \(Wording.menuFirst) an effect to reset it alone.")
        }
        static let split = "Effect 1 and 2 side by side, each for the parts set to it; then Effect 3, on every part."
        static let chain = "Effect 1, then 2, then 3: a part joins at the effect it's set to and goes on through the rest."
        static let dry = "Dry"
        static let dryHelp = "The sound as it comes out of the effects, without the chorus or reverb."
        static let noEffect = "No effect"
        static let noEffectHelp = "Parts set to no effect go straight to Effect 3."
        static let effect = "Effect"
        static let out = "Out"
        static func partTip(_ title: String, sound: String?, sends: String) -> String {
            tip("\(title): \(Wording.sound(sound)), \(sends).",
                "\(Wording.tap) to set its effect and sends below; \(Wording.menu) to pick its effect.")
        }
        /// A part's block, for VoiceOver.
        static func partValue(sound: String?, sends: String, edited: Bool) -> String {
            "\(Wording.sound(sound)), \(sends)\(edited ? ", \(changed.lowercased())" : "")"
        }
        static func blockTip(_ name: String, summary: String, copyable: Bool) -> String {
            tip("\(name): \(summary).",
                "\(Wording.tap) to show its settings below; \(Wording.menu) to reset\(copyable ? " or copy" : "") it.")
        }
        static func reset(_ effect: String) -> String { "Reset \(effect)" }
        static func resetTip(_ effect: String, type: String, resettable: Bool) -> String {
            resettable
                ? tip("\(effect)'s settings, controls and sends back to \(type)'s own. Its type stays.", Wording.resetThem)
                : tip("\(effect)'s settings are \(type)'s own.", "Change one to reset it later. Reset Effects, at the top, puts the types back too.")
        }
    }

    /// Presets: the arrangement's header, the naming and unsaved questions.
    enum Presets {
        static var effectsTip: String {
            tip("Every effect, and how each part's sound flows through them.", "\(Wording.tap) to see and set them.")
        }
        static var looperTip: String {
            tip("Loops of what you play, a track for each part.", "\(Wording.tap) to record and play them (⇧⌘L).")
        }
        static let hasLoops = "Has loops for the Looper"
        static let revertToSaved = "Revert to Saved"
        static let notSaved = "Not saved"
        static var presetTip: String {
            tip("The preset playing.", "\(Wording.tap) to start a new one, save it as a new one, or rename it.")
        }
        static func presetLabel(_ name: String?) -> String { "Preset: \(name ?? notSaved.lowercased())" }
        static func updateTip(_ name: String) -> String {
            tip("\(name) is changed.", "\(Wording.tap), or press ⌘S, to update it with what's playing.")
        }
        static func updates(_ name: String) -> String { "Updates \(name)" }
        /// One of the app's presets, changed: saving makes a new one of yours (D-76).
        static func saveAsNewTip(_ name: String) -> String {
            tip("\(name) comes with the app and stays as it is.", "\(Wording.tap), or press ⌘S, to save your changes as a new preset.")
        }
        static let savesAsNew = "Saves your changes as a new preset"
        static let saveAsNew = "Save as New Preset"
        static let dontSave = "Don't Save"
        static let unsavedMessage = "Your changes will be lost if you don't save them."
        /// The unsaved question: to your preset loaded, or, for one of the
        /// app's or a setup never saved, as a new one.
        static func unsavedTitle(_ yours: String?) -> String {
            yours.map { "Save changes to “\($0)”?" } ?? "Save your changes as a new preset?"
        }
        static let rename = "Rename"
        static let name = "Name"
        static let renamePreset = "Rename Preset"
        static let updateWithWhatsPlaying = "Update with What's Playing"
        static let newWithThisSound = "New with This Sound"
    }

    /// The Edit panel: tabs, changes, Compare.
    enum Editor {
        static var tabHow: String { "\(Wording.tap) to show it." }
        static func open(_ window: String) -> String { "Open \(window)" }
        static let nothingChanged = "Nothing changed from the sound."
        static let part = "Part"
        static func changeTip(_ label: String, text: String) -> String {
            tip("\(label): \(text).", "\(Wording.tap) to put it back.")
        }
        static func reset(_ label: String) -> String { "Reset \(label)" }
        static let compare = "Compare"
        /// What Compare plays as it was, by default.
        static let compared = "the sound"
        static func compareTip(_ what: String) -> String {
            tip("Compare: hear \(what) as it was made.", "Hold to hear it without your changes; let go to hear them again.")
        }
    }

    /// The sidebar.
    enum Places {
        static let places = "Places"
        static func disclosure(_ place: String, open: Bool) -> String { open ? "Close \(place)" : "Open \(place)" }
    }

    /// The Devices button's tooltip.
    static func devicesTip(_ connection: String, externalMidi: Bool) -> String {
        tip("\(keyboard): \(connection). The GO:KEYS' connection, channel, tempo and keys"
                + (externalMidi ? "; the P-6's connection." : "."),
            "\(Wording.tap) to open them.")
    }

    /// The Devices sheet.
    enum DevicesSheet {
        static let howItWorks = "How it works"
        static let help = "Help"
        static let versionAndCredits = "Version and credits"
        static let about = "About"
        static let bluetooth = "Bluetooth"
        static let midiChannel = "MIDI channel"
        static let stopSound = "Stop sound"
        static let stop = "Stop"
        static var stopTip: String {
            tip("\(Item.stopSound): every note on every part stops now, held or not.", "\(Wording.tap) when notes hang.")
        }
        static let p6 = "Roland P-6"
        static func p6State(_ device: DeviceView?) -> String {
            guard let device else { return "Connect it with a USB cable for the Looper." }
            return device.state == .connected ? "Connected · its clock leads the Looper" : device.detail
        }
        static let loopsEarly = "Loops play early"
        static func loopsEarlyHint(p6: Bool) -> String {
            "Raise it if the \(Window.looper)'s loops lag \(p6 ? "the P-6" : "its click"), lower it if they rush."
        }
        static let keysEarlier = "Keys record earlier"
        static let keysEarlierHint = "Raise it if what you record in the \(Window.looper) from the keys plays back late, lower it if early."
        static func ms(_ ms: some BinaryInteger) -> String { "\(ms) ms" }
    }

    /// The zone map's lanes.
    enum Zones {
        static var addTip: String { tip("A new part, on every key, over the others.", "\(Wording.tap) to add it.") }
        static let addHint = "Adds a part on every key, over the others"
        static func label(_ title: String, sound: String?) -> String { "\(title), \(Wording.sound(sound))" }
        static func muteAction(_ muted: Bool) -> String { muted ? "Unmute" : "Mute" }
        static func soloAction(_ soloed: Bool) -> String { soloed ? "Unsolo" : "Solo" }
        static func midiOnlyAction(_ midiOnly: Bool) -> String { midiOnly ? "Play from the keys" : "Play from MIDI only" }
        static func duplicate(_ part: String) -> String { "Duplicate \(part)" }
        static let copySettingsTo = "Copy Settings to"
        static func copySettings(to part: String) -> String { "\(copySettingsTo) \(part)" }
        /// Another part, in a menu: `[2] JUNO Piano 1`.
        static func other(_ part: UInt8, sound: String?) -> String { "\(number(Int(part))) \(Wording.sound(sound))" }
        static func laneTip(_ title: String, sound: String?, keys: String) -> String {
            tip("\(title): \(Wording.sound(sound)) · \(keys).",
                "\(Wording.tap) to pick its sound; \(Wording.doubleTap.lowercased()) to edit it. Drag an end to set its keys, or the middle to move them.")
        }
        static func editTip(open: Bool) -> String {
            open
                ? tip("The Edit panel, open for this part.", "\(Wording.tap), or press ⌘E, to close it.")
                : tip("This part's settings, its sound's and its layers'.", "\(Wording.tap), or press ⌘E, to edit them.")
        }
        /// Its keys, or its channel while it plays from MIDI only, and its
        /// octave shift: `From C4 · Oct +1`.
        static func keys(_ zone: ZoneView) -> String {
            if zone.midiOnly { return "MIDI only · \(channel(zone.part + 1))" }
            return switch zone.octave {
            case 0: zone.keys
            case let shift: "\(zone.keys) · Oct \(shift > 0 ? "+" : "−")\(abs(shift))"
            }
        }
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

/// A tooltip in two parts: what something is or does, then, after an
/// empty line, how to use it (click, drag …).
func tip(_ what: String, _ how: String) -> String {
    "\(what)\n\n\(how)"
}

extension ControlView {
    /// Its tooltip: what it does to the sound, then how to change it.
    @MainActor
    func tooltip(_ how: String) -> String {
        let help = Texts.shared.settings[setting] ?? ""
        let what = help.isEmpty ? "\(label)." : "\(label): \(help)"
        return tip(active ? what : "\(what)\n\n\(Wording.Controls.inactive)", how)
    }
}
