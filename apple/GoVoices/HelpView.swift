import App
import SwiftUI

/// The app's icon, drawn: the keyboard's round button with GO:V on it.
struct AppBadge: View {
    var size: CGFloat = GoKeys.s(96)

    var body: some View {
        ZStack {
            Circle().fill(GoKeys.accent)
            Circle().fill(GoKeys.panel).padding(size * 0.05)
            Text("GO:V")
                .font(.custom(GoKeys.labelFace, fixedSize: size * 0.27).weight(.bold))
                .foregroundStyle(GoKeys.selectedText)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// Done, on iPhone and iPad, where About and Help are sheets.
private struct DoneButton: View {
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        #if os(iOS)
        Button(Wording.Item.done) { dismiss() }
            .buttonStyle(QuietButtonStyle())
        #endif
    }
}

// MARK: - About

/// About Go:Voices: what it is, its version, and (opened) whose work it
/// builds on. As tall as what it shows: opening Credits grows it.
struct AboutView: View {
    /// Whether the Looper is switched on.
    let looperOn: Bool
    let send: (Event) -> Void

    private struct Credit: Identifiable {
        let name: String
        let author: String?
        let url: String?
        var id: String { name }
    }

    /// Whose work it builds on, in short: the README has the rest.
    private let credits = [
        Credit(name: "GO:Plus", author: "waldt", url: "https://github.com/waldt/goplus"),
        Credit(name: "GO Tone Bridge", author: "madbadware", url: "https://github.com/madbadware/go-tone-bridge"),
        Credit(name: "Crux", author: "Red Badger", url: "https://github.com/redbadger/crux"),
        Credit(name: "Quicksand, Space Grotesk, JetBrains Mono", author: "SIL Open Font License", url: nil),
    ]

    /// Credits, opened: closed to start with.
    @State private var showingCredits = false

    private var version: String {
        let info = Bundle.main.infoDictionary
        let short = info?["CFBundleShortVersionString"] as? String ?? "–"
        let build = info?["CFBundleVersion"] as? String ?? "–"
        return "\(short) (\(build))"
    }

    var body: some View {
        VStack(spacing: GoKeys.section) {
            VStack(spacing: GoKeys.page) {
                AppBadge(size: GoKeys.s(80))
                VStack(spacing: GoKeys.tight) {
                    Text(Wording.appName).goKeys(.display)
                    Text("Version \(version)").goKeys(.readout, color: GoKeys.dim)
                }
                Text(Wording.tagline)
                    .goKeys(.row, color: GoKeys.text)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: GoKeys.s(300))
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack(spacing: GoKeys.gap) {
                Button {
                    withAnimation(.easeOut(duration: 0.15)) { showingCredits.toggle() }
                } label: {
                    Label("Credits", systemImage: showingCredits ? "chevron.up" : Symbol.opens)
                }
                .buttonStyle(QuietButtonStyle(on: showingCredits))
                .accessibilityValue(showingCredits ? "Shown" : "Hidden")
                if let guide = URL(string: Wording.guide) {
                    Link(destination: guide) {
                        Label("User Guide", systemImage: Symbol.link)
                    }
                    .buttonStyle(QuietButtonStyle())
                    .help(tip("The full guide, with pictures, on the web.", Wording.guide))
                }
                if let source = URL(string: Wording.repository) {
                    Link(destination: source) {
                        Label("Source", systemImage: Symbol.link)
                    }
                    .buttonStyle(QuietButtonStyle())
                    .help(Wording.repository)
                }
            }
            .fixedSize()
            experimental
            if showingCredits {
                Well {
                    Rows {
                        ForEach(credits) { row($0) }
                        row(Credit(name: "Full acknowledgements", author: "in the README", url: Wording.repository))
                    }
                }
                .transition(.opacity)
            }
            Text("Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. Go:Voices isn't affiliated with or endorsed by Roland.")
                .goKeys(.detail, color: GoKeys.dim)
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, GoKeys.section)
        // Clear of the window's buttons, in its hidden title bar.
        .padding(.top, GoKeys.s(36))
        .padding(.bottom, GoKeys.section)
        .frame(maxWidth: .infinity)
        .overlay(alignment: .topTrailing) { DoneButton().padding(GoKeys.page) }
        .goKeysWindow()
    }

    /// What's still being tried, off until switched on: the Looper.
    private var experimental: some View {
        let on = looperOn
        return VStack(alignment: .leading, spacing: GoKeys.tight) {
            CellLabel(text: "Experimental")
            Well {
                Rows {
                    CardRow(title: Wording.Window.looper, hint: Self.looperHint) {
                        SwitchPad(name: Wording.Window.looper, on: on) { send(.switchLooper(!on)) }
                    }
                }
            }
        }
        .help(tip(
            "\(Wording.Window.looper): \(on ? "on" : "off"). Still being tried: it may change, or go.",
            "\(Wording.tap) to switch it \(on ? "off" : "on")."
        ))
    }

    private static let looperHint: String = {
        let what = "Records loops of what you play, from the keys or a P-6 on USB."
        #if os(macOS)
        return what + " In the Window menu (⇧⌘L)."
        #else
        return what
        #endif
    }()

    @ViewBuilder
    private func row(_ credit: Credit) -> some View {
        let content = HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                Text(credit.name).goKeys(.name)
                if let author = credit.author {
                    Text(author).goKeys(.detail, color: GoKeys.dim)
                }
            }
            Spacer(minLength: 0)
            if credit.url != nil {
                Image(systemName: Symbol.link)
                    .icon(.mark)
                    .foregroundStyle(GoKeys.dim)
            }
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .contentShape(Rectangle())

        if let url = credit.url, let link = URL(string: url) {
            Link(destination: link) { content }
                .buttonStyle(.plain)
                .help(url)
        } else {
            content
        }
    }
}

// MARK: - Help

/// How to use the app, a topic at a time: each a card of short points,
/// the thing to do first, then how, with the detail as bullets under it;
/// some topics open with a picture. An index at the top jumps to each.
struct HelpView: View {
    /// Whether the Looper's switched on: its topic and shortcut show.
    var looper = false

    private struct Point: Hashable {
        let lead: String
        let text: String
        let more: [String]
    }

    private struct Topic: Identifiable {
        let icon: String
        let title: String
        var diagram: HelpDiagram?
        let points: [Point]
        /// The Looper's: shown only while it's switched on.
        var looper = false
        var id: String { title }
    }

    /// The cards' width.
    private static var column: CGFloat { GoKeys.s(560) }
    /// The cards and their margins: the window's width to open at.
    static var width: CGFloat { column + GoKeys.section * 2 }

    private static func point(_ lead: String, _ text: String, _ more: String...) -> Point {
        Point(lead: lead, text: text, more: more)
    }

    private static let topics: [Topic] = [
        Topic(icon: Symbol.connect, title: "Connecting", points: [
            point("Pair once.", pairing),
            point("Then it connects by itself.", "The Devices button's light says how it's going:",
                  "Green: connected", "Amber: connecting", "Red: not connected"),
            point("No keyboard yet?", "The Layers and Drum Kit Editors need one to read the sound from. The Devices button connects one."),
            point("Channel 1,", "unless you pick another from the Devices button."),
        ]),
        Topic(icon: Symbol.search, title: "Finding sounds", points: [
            point("Browse", "a bank or category in the tree, or All sounds, Favourites or Recent."),
            point("Tags", "under the banks list the sounds built on a machine's waves (TB-303, Juno, Jupiter-8 …) or a kind of wave (super saw, noise, pad, vocal …).",
                  "Each sound shows its first tags beside its name, where there's room."),
            point(Wording.Item.search, "finds sounds by name in whatever is listed, then by the waves they play and their tags: “303”, “juno”, “noise”."),
            point(Wording.Item.moreLikeThis, "(\(Wording.menu) a sound) lists the sounds built on the same waves, the most alike first."),
            point("A dimmed sound", "plays waves the GO:KEYS hasn't got: it's silent here."),
            point("\(Wording.tap) a sound", "to send it to the keyboard\(Wording.steps).",
                  "Notes you're holding keep their sound."),
            point("Star a sound", "to keep it in Favourites."),
        ]),
        Topic(icon: Symbol.keyboard, title: "Splits and layers", diagram: .splitAndLayer, points: [
            point("Each lane is a part:", "a sound on its own keys, up to seven.",
                  "The lit lane is selected: the sound you pick goes to it.",
                  "Oct +1 on a lane: its octave is shifted."),
            point("Drag a lane's ends", "to set its keys, or its middle to move it.",
                  "Side by side, parts split the keyboard.",
                  "Over the same keys, they layer."),
            point(Wording.Item.addPart, "puts a new part on every key, over the others, with the selected part's sound and settings.",
                  "Drag its ends to give it its own keys.",
                  "Remove, in a lane's menu, gives its keys to a neighbour; the parts after it keep their settings.",
                  "Duplicate, in the same menu, adds a copy of the part (sound, settings, edits and keys) over the same keys; a MIDI-only part's copy is MIDI only too."),
            point("The speaker", "on a lane mutes or unmutes its part. Muted lanes fade."),
            point("The headphones", "on a lane solo its part: only it is heard.",
                  "\(Wording.tap) again, or another part's, to hear them all.",
                  "A muted part plays while it's soloed, then is muted again.",
                  "Solo silences parts played from MIDI too.",
                  "A solo lasts until the app quits."),
            point("The plug", "on a lane plays its part only from MIDI on its channel (part 2 on channel 2), not the keys.",
                  "Play a beat from Live on one part while the keys play the others.",
                  "The keys always play at least one part.",
                  "A part the app no longer plays is silent: MIDI on its channel plays nothing."),
            point("Copy Settings to,", "in a lane's menu, gives another part this one's Part-tab settings (level, tuning, glide …).",
                  "Not its sound, layers or keys."),
            point("\(Wording.doubleTap) a lane", "to edit its part."),
        ]),
        Topic(icon: Symbol.settings, title: "Editing a part", points: [
            point("EDIT,", "on the lit lane, opens the Edit panel for its part."),
            point("Part tab:", "how you play this part.",
                  "Level, pan, octave, mono and glide",
                  "Tuning, with stretch tuning and analog feel",
                  "Offsets on the sound's filter, envelope and vibrato",
                  "Which effect it plays through, and its sends: \(Wording.tap.lowercased()) the line to open Effects",
                  "Kept when you pick another sound. From sound leaves a setting to the sound until you set it."),
            point(Wording.hover, "to see what it does to the sound, and Roland's name for it."),
            point("Changed settings", "show a red ring. The tab's Reset puts them back:",
                  "Reset Part: the part's settings",
                  "Reset Layers: the sound's layers, mix and modulation",
                  "Reset Changes: both"),
            point("Compare,", "beside Reset: hold it to hear the sound as it was made; let go to hear your changes again."),
            point("Changes tab:", "every setting you've changed, with its value, to put back one at a time.",
                  "Named by where it is: Layer 2 · Filter · Cutoff",
                  "Its Reset Changes puts back all of them."),
        ]),
        Topic(icon: Symbol.layers, title: "Shaping a sound", diagram: .sound, points: [
            point("A sound is up to four layers", "(Roland calls them tones), mixed together.",
                  "Each has its own wave, pitch, filter and amp, two LFOs and a step LFO."),
            point("On the Mac,", "layers are edited in the Layers Editor, a window the Part tab opens (or ⌘L). Keep it open while you play: it follows the part you edit, and becomes the Drum Kit Editor when the part plays a kit."),
            point("Picking another sound", "starts its layers afresh, as the keyboard has them: your layer edits go, and Undo brings them back. Save a preset to keep them.",
                  "The Part tab's settings stay"),
            point("A layer's pad", "picks it in the Layers Editor; an arrow runs to its blocks.",
                  "Power icon: switch it on or off (faded while off)",
                  "Headphones: play it alone while you shape it; switching a layer on or off brings the others back",
                  "Its menu copies, pastes or resets it",
                  "All edits every playing layer at once, each by the same amount"),
            point("\(Wording.tap) a block", "to show its settings below; \(Wording.menu) it to reset it."),
            point("Its wave:", "‹ and › step through the keyboard's waves; Choose… lists them all, to search by name."),
            point("The step LFO's bars", "are its steps, up or down from the middle: drag across them to draw a pattern."),
            point("Playing it:", "key follow brightens a layer up the keys; velocity makes it brighter or louder the harder you play.",
                  "Each velocity curve is drawn in its menu, from Linear to Reverse S",
                  "Fixed ignores how hard you play"),
            point("Mix", "(Roland's Tone Mix Table): how the layers combine.",
                  "In pairs, through the booster or ring modulation, or picked by velocity",
                  "Each layer's keys and velocities as lanes to drag, all four over one keyboard"),
            point("Modulation:", "what the keyboard's red pad moves as you hold it, and which layers follow it.",
                  "Its modulation builds up wherever you touch; the amounts set how far and which way",
                  "Both pads bend the pitch from their middle, as far as Bend range in the Part tab"),
            point("Other routes,", "under the red pad's, a card each.",
                  "What drives it: velocity, key position, an LFO, an envelope, the silver pad, the sustain pedal …",
                  "Up to four things it moves, and how far",
                  "For each layer: Off, On or Reverse (the other way)",
                  "Add Route starts one while the sound has one free; Remove takes one away"),
        ]),
        Topic(icon: Symbol.kit, title: "Drum kits", points: [
            point("A part playing a kit", "edits it drum by drum: on the Mac in the Drum Kit Editor, which the Part tab opens (or ⌘L); elsewhere in its Drum Kit tab.",
                  "The Part tab keeps what works on a kit: no mono, glide, vibrato or scale tunings"),
            point("Picking another sound", "starts the kit afresh: your drum edits go, and Undo brings them back. Save a preset to keep them."),
            point("The kit's keys", "run across the top as the keyboard's, each drum's name down its key; scroll with the mouse wheel.",
                  "\(Wording.tap) a key, or hit it on the keyboard, to show its settings",
                  "Follow Keys off keeps the key shown while you play",
                  "A number on a key is its choke group"),
            point("Each key's four waves", "are cards: on or off, ‹ and › to step, Choose… to search by name, then level, tune and pan.",
                  "With Waves by velocity on (Hits card), each wave's softest and hardest hit",
                  "Waves the GO:KEYS hasn't are named as missing: give the key another"),
            point("Its settings", "sit in cards: Sound, Filter, the amp, filter and pitch envelopes, Hits, Random and Sends."),
            point("Choke group:", "keys in the same group cut each other off, as a closed hi-hat stops the open one.",
                  "The Hits card names the keys it shares one with"),
            point("Copy and paste", "a key whole, waves, envelopes and name, onto another key, in this kit or another; \(Wording.menu) a key for the same."),
            point("Reset", "puts a key, or the whole kit, back as the kit had it; Compare hears it as made; the Changes tab lists each change."),
            point("Kit presets", "make the kits whose waves the GO:KEYS lacks whole:",
                  "808 Kit Whole, EDM Kit 1 Whole, Drum&Bs Kit Whole",
                  "909 Kit Rebuilt: its toms, clap, rim and hats built as the 909 made them",
                  "808 Kit Long: the 808 drums, with a long 808 bass on C4 to C6",
                  "Lo-fi Kit: darker, shorter, through Lo-fi compress"),
        ]),
        Topic(icon: Symbol.presets, title: "Presets", points: [
            point("A preset keeps everything:", "the parts, their sounds, keys and edits."),
            point("Save one", "from the menu on its name, at the top left. Once it's changed, Save updates it."),
            point("Play a set:", "presets are in the tree, in order\(Wording.steps)."),
            point("The Presets section", "in the sidebar: All Presets, Yours (the presets you've saved) and Sound Presets (those that come with the app).",
                  "A new preset goes in Yours; one you update or rename stays where it was."),
            point("New,", "in the same menu, starts again: one part playing 88StageGrand, every setting the keyboard's own.",
                  "A sound's menu starts one with that sound.",
                  "Revert to Saved throws a preset's changes away.",
                  "Before you leave unsaved changes, the app asks whether to save them."),
            point("Undo (⌘Z)", "takes back any change: a sound, a setting, a part, a preset saved, updated or deleted.",
                  "Redo (⇧⌘Z) does it again. The Edit menu names what each would do.",
                  "Sounds picked one after another on a part, and one turn of a knob, each undo as one step.",
                  "Typing in a field, ⌘Z undoes the typing first."),
        ]),
        Topic(icon: Symbol.effects, title: Wording.Window.effects, diagram: .effects, points: [
            point("Effects,", "beside the Devices button, opens its own window: keep it open while you play.",
                  "It draws how each part's sound flows, from the part to out",
                  "A line joins each part to its effect; faded blocks do nothing as things are"),
            point("\(Wording.tap) a block", "to set it below.",
                  "A part: its effect and its reverb and chorus sends (\(Wording.menu) it to pick its effect)",
                  "An effect: its type and settings"),
            point("\(Wording.menu.capitalized) a block", "to reset its settings to its type's own (the type stays), or to copy an effect to another; a picked effect has Reset beside its type too.",
                  "Reset Effects, beside Split or Chain, puts everything back as the keyboard has it, types and wiring too",
                  "Each part's effect and sends stay: Reset Part puts them back"),
            point("Effect 1 and Effect 2", "are multi-effects that parts pick between.",
                  "Effect 3 comes after them, on every part: the keyboard's own, which its Func + red pads change",
                  "From sound plays the effect the first part's sound comes with"),
            point("Wiring,", "over the flow: Split or Chain.",
                  "Split: Effect 1 and 2 side by side, then Effect 3, as the keyboard has them",
                  "Chain: Effect 1, then 2, then 3, for stacking effects on one sound (a drive, a rotary, a delay)",
                  "In a chain, Effect 1 hears all three, Effect 2 the last two, Effect 3 only the last"),
            point("56 types,", "in groups; the type's settings follow in cards.",
                  "Filters: a step filter, wah, a talking vowel filter",
                  "Tone and dynamics: equalizer, isolator, compressor, limiter, gate …",
                  "Modulation: phasers, choruses, Space-D, tremolo, a step pan, rotaries, ring modulators …",
                  "Drive and amps",
                  "Lo-fi: a bit crusher, an old radio, a telephone, a record player …",
                  "Delays (long, analog, shuffled, reversed …), reverbs (gated too) and a piano's string resonance",
                  "Pitch shifters, for harmonies, and a step pitch shifter for arpeggios"),
            point("Step bars:", "the 16 steps of a slicer, step filter, step pan, step ring mod or step pitch shifter; drag across them, as the step LFO's."),
            point("Controls", "move an effect's settings while you play, up to four.",
                  "From the red pad, bend (either pad) or the sustain pedal",
                  "Each moves a setting the type allows (a rotary's speed, a delay's feedback, a drive …), up or down",
                  "A setting set to a note value (1/8 …) doesn't move",
                  "A switch, such as a rotary's Slow/Fast, flips each time the pad passes halfway",
                  "Bend: right as the amount says, left the other way; with Bend range at 0 it moves only the effect",
                  "The pads reach them through a part the keys play, even when the effect's own parts are MIDI only"),
            point("Func + red pads,", "on the keyboard, switch Effect 3 and change one of its settings.",
                  "The type you picked stays, but the app doesn't see the change."),
            point("Two sends to the reverb and chorus", "add up.",
                  "A part's own (on its block) send the part before its effect",
                  "An effect's own (in its Output settings) send what comes out of it, such as a delay's echoes",
                  "An effect's start at 0, as the keyboard has them; a line runs from one that sends"),
            point("A part's sends scale its layers'.", "Each layer has its own dry, chorus and reverb levels (Layers › Amp › Sends).",
                  "Many sounds' layers send nothing to the chorus, so turning a part's Chorus up sets every layer's to full, except one you've set yourself."),
            point("Reverb and Chorus", "are shared by every part.",
                  "The reverb can be a Delay, for echoes",
                  "Switch them on or off in their settings",
                  "From sound uses the first part's sound's own; its Level then does nothing"),
        ]),
        Topic(icon: Symbol.looper, title: Wording.Window.looper, points: [
            point("The Looper,", "in the Window menu (⇧⌘L), records what you play into clips: one track for each part, so track [2] plays part [2]."),
            point("Without a P-6,", "it keeps its own time, at the keyboard's tempo.",
                  "Play, or Space, starts and stops it",
                  "− and + set the tempo: the keyboard's own, as in Devices",
                  "Click ticks each beat on the Mac, louder on a bar's first"),
            point("With a P-6", "on USB, its clock leads: start and stop it there.",
                  "Each track records the P-6 or the keys (its menu's Source)",
                  "Granular switches the P-6's own granular sound"),
            point("Arm a track", "to play and record its part: while it's armed, the keys play that part alone, even a MIDI-only one. Disarm it and every part plays as set.",
                  "⌘-click arms more than one"),
            point("Record", "starts a clip at the next bar, in the slot under the cursor; Record again ends it at a bar line.",
                  "Capture makes a clip of what you just played, without pressing Record",
                  "Overdub plays over a loop, adding to it"),
            point("Scenes", "launch a column of clips at once (or 1–8). Launch sets when clips start: the next half bar, bar or two bars."),
            point("\(Wording.menu.capitalized) a clip", "to double, quantise, rename or play it once (a fill)."),
            point("Mute", "silences a track, its clips running on in time. A part muted in the arrangement silences its track too."),
            point("Undo (⌘Z)", "takes back clip and track changes too: a recording, an overdub pass, quantise, double, rename, delete, mute.",
                  "A clip put back while it plays keeps playing in time",
                  "Not while a track is recording, counting in or overdubbing"),
            point("In Devices,", "the P-6 card says whether it's connected, and sets its timing with the GO:KEYS: how early loops play, and how much earlier notes from the keys record. Loops lag or rush? Set them there."),
        ], looper: true),
        Topic(icon: Symbol.keyboardSettings, title: "The Devices button", points: [
            point("The GO:KEYS:", "connecting it, the MIDI channel, Stop Sound, and the tempo that synced LFOs and delays follow."),
        ]),
        Topic(icon: Symbol.look, title: "The look", points: [
            point("Text Size,", "in the View menu: Compact or Comfortable (⌘− and ⌘=)."),
            point("Theme,", "in the View menu: the keyboard's red body round the panels, or dark."),
        ]),
    ]

    private static let pairing: String = {
        #if os(macOS)
        "In Audio MIDI Setup: Window › Show MIDI Studio › Configure Bluetooth."
        #else
        "Tap the Devices button at the top right, then Pair keyboard…"
        #endif
    }()

    /// A shortcut: its keys, and what it does.
    private struct Shortcut: Hashable {
        let keys: [String]
        let action: String
        /// The Looper's: shown only while it's switched on.
        var looper = false
    }

    private static let shortcuts = [
        Shortcut(keys: ["⌘", "F"], action: Wording.Item.search),
        Shortcut(keys: ["esc"], action: "Clear the search"),
        Shortcut(keys: ["↑"], action: "Previous sound or preset (or ⌘←)"),
        Shortcut(keys: ["↓"], action: "Next sound or preset (or ⌘→)"),
        Shortcut(keys: ["⌘", "1–7"], action: "Select a part"),
        Shortcut(keys: ["⌥", "⌘", "1–7"], action: "Mute or unmute a part"),
        Shortcut(keys: ["⌘", "E"], action: "Open or close the Edit panel"),
        Shortcut(keys: ["⌘", "L"], action: "Open the Layers Editor, or the Drum Kit Editor"),
        Shortcut(keys: ["⇧", "⌘", "L"], action: "Open the Looper", looper: true),
        Shortcut(keys: ["⌘", "Z"], action: Wording.Item.undo),
        Shortcut(keys: ["⇧", "⌘", "Z"], action: Wording.Item.redo),
        Shortcut(keys: ["⌘", "N"], action: Wording.Item.new),
        Shortcut(keys: ["⌘", "S"], action: "Save the preset"),
        Shortcut(keys: ["⇧", "⌘", "S"], action: "Save as a new preset"),
        Shortcut(keys: ["⌘", "−"], action: "Smaller text (Compact)"),
        Shortcut(keys: ["⌘", "="], action: "Bigger text (Comfortable)"),
        Shortcut(keys: ["⌘", "?"], action: "This help"),
    ]

    private static let shortcutsTitle = "Shortcuts"

    /// The topics shown: the Looper's only while it's switched on.
    private var topics: [Topic] { Self.topics.filter { looper || !$0.looper } }

    /// The topics to jump to, as the index lists them.
    private var index: [(title: String, icon: String)] {
        var all = topics.map { ($0.title, $0.icon) }
        #if os(macOS)
        all.append((Self.shortcutsTitle, Symbol.shortcuts))
        #endif
        return all
    }

    var body: some View {
        ScrollViewReader { scroller in
            Scroller {
                VStack(alignment: .leading, spacing: GoKeys.section) {
                    header
                    topicIndex(scroller)
                    ForEach(topics) { topic in
                        Card(title: topic.title, icon: topic.icon) {
                            Rows {
                                if let diagram = topic.diagram {
                                    diagram.view
                                        .padding(GoKeys.page)
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                        .accessibilityElement(children: .ignore)
                                        .accessibilityLabel(diagram.description)
                                }
                                ForEach(topic.points, id: \.self) { pointView($0) }
                            }
                        }
                        .id(topic.title)
                    }
                    #if os(macOS)
                    shortcutsCard.id(Self.shortcutsTitle)
                    #endif
                }
                .frame(maxWidth: Self.column, alignment: .leading)
                .padding(GoKeys.section)
                .frame(maxWidth: .infinity)
            }
        }
        .goKeysWindow()
    }

    private var header: some View {
        HStack(spacing: GoKeys.page) {
            AppBadge(size: GoKeys.s(44))
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                #if os(iOS)
                // The Mac's window has it in its title bar.
                Text(Wording.Window.help).goKeys(.title)
                #endif
                Text(Wording.tagline).goKeys(.detail, color: GoKeys.dim)
            }
            Spacer(minLength: 0)
            DoneButton()
        }
    }

    /// Every topic as a button that scrolls to it, wrapping as wide as the
    /// cards.
    private func topicIndex(_ scroller: ScrollViewProxy) -> some View {
        FlowLayout(spacing: GoKeys.tight) {
            ForEach(index, id: \.title) { entry in
                Button {
                    withAnimation(.easeOut(duration: 0.2)) { scroller.scrollTo(entry.title, anchor: .top) }
                } label: {
                    Label(entry.title, systemImage: entry.icon)
                }
                .buttonStyle(QuietButtonStyle())
            }
        }
    }

    /// A point: its lead and short text, then any detail as bullets.
    private func pointView(_ point: Point) -> some View {
        VStack(alignment: .leading, spacing: GoKeys.gap) {
            Text("\(Text(point.lead).fontWeight(.semibold).foregroundStyle(GoKeys.text)) \(point.text)")
                .goKeys(.row, color: GoKeys.dim)
                .lineSpacing(GoKeys.s(3))
                .fixedSize(horizontal: false, vertical: true)
            ForEach(point.more, id: \.self) { line in
                HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
                    Circle().fill(GoKeys.faint).frame(width: GoKeys.s(5), height: GoKeys.s(5))
                        .alignmentGuide(.firstTextBaseline) { $0[.bottom] + GoKeys.s(2) }
                    Text(line)
                        .goKeys(.row, color: GoKeys.dim)
                        .lineSpacing(GoKeys.s(3))
                        .fixedSize(horizontal: false, vertical: true)
                }
                .padding(.leading, GoKeys.tight)
            }
        }
        .padding(GoKeys.page)
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }

    #if os(macOS)
    private var shortcutsCard: some View {
        Card(title: Self.shortcutsTitle, icon: Symbol.shortcuts) {
            Rows {
                ForEach(Self.shortcuts.filter { looper || !$0.looper }, id: \.self) { shortcut in
                    HStack(spacing: GoKeys.page) {
                        HStack(spacing: GoKeys.joined) {
                            ForEach(shortcut.keys, id: \.self) { Keycap(key: $0) }
                        }
                        .frame(width: GoKeys.s(84), alignment: .leading)
                        Text(shortcut.action).goKeys(.row)
                    }
                    .padding(.horizontal, GoKeys.page)
                    .padding(.vertical, GoKeys.gap)
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }
    #endif
}

/// Views in rows, each as wide as it needs, wrapping onto the next row.
private struct FlowLayout: SwiftUI.Layout {
    var spacing: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let rows = arrange(subviews, width: proposal.width ?? .infinity)
        let height = rows.last.map { $0.y + $0.height } ?? 0
        // As wide as its widest row, never the width offered: offered
        // infinity (the window's ideal size), it would open the window as
        // wide as the screen.
        return CGSize(width: rows.map(\.width).max() ?? 0, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        for row in arrange(subviews, width: bounds.width) {
            for (index, x) in zip(row.items, row.xs) {
                subviews[index].place(at: CGPoint(x: bounds.minX + x, y: bounds.minY + row.y), proposal: .unspecified)
            }
        }
    }

    private struct Row {
        var items: [Int] = []
        var xs: [CGFloat] = []
        var y: CGFloat = 0
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    private func arrange(_ subviews: Subviews, width: CGFloat) -> [Row] {
        var rows = [Row()]
        for (index, subview) in subviews.enumerated() {
            let size = subview.sizeThatFits(.unspecified)
            if !rows[rows.count - 1].items.isEmpty, rows[rows.count - 1].width + spacing + size.width > width {
                let last = rows[rows.count - 1]
                rows.append(Row(y: last.y + last.height + spacing))
            }
            var row = rows[rows.count - 1]
            let x = row.items.isEmpty ? 0 : row.width + spacing
            row.items.append(index)
            row.xs.append(x)
            row.width = x + size.width
            row.height = max(row.height, size.height)
            rows[rows.count - 1] = row
        }
        return rows
    }
}

/// A key of a shortcut, as a small raised cap.
private struct Keycap: View {
    let key: String

    var body: some View {
        Text(key)
            .goKeys(.readout, color: GoKeys.text)
            .frame(minWidth: GoKeys.s(20), minHeight: GoKeys.s(20))
            .padding(.horizontal, GoKeys.tight)
            .background(GoKeys.control, in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .overlay {
                RoundedRectangle(cornerRadius: GoKeys.radius).strokeBorder(GoKeys.line, lineWidth: GoKeys.hairline)
            }
    }
}
