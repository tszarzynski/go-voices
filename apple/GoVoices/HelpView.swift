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
        Button("Done") { dismiss() }
            .buttonStyle(FlatButtonStyle())
        #endif
    }
}

// MARK: - About

/// About Go:Voices: what it is, its version, and (opened) whose work it
/// builds on. As tall as what it shows: opening Credits grows it.
struct AboutView: View {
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
                    Text("Go:Voices")
                        .font(.ui(26, weight: .bold, relativeTo: .title, family: GoKeys.labelFace))
                        .foregroundStyle(GoKeys.text)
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
                    Label("Credits", systemImage: showingCredits ? "chevron.up" : "chevron.down")
                }
                .buttonStyle(FlatButtonStyle(on: showingCredits))
                .accessibilityValue(showingCredits ? "Shown" : "Hidden")
                if let source = URL(string: Wording.repository) {
                    Link(destination: source) {
                        Label("Source", systemImage: "arrow.up.right")
                    }
                    .buttonStyle(FlatButtonStyle())
                    .help(Wording.repository)
                }
            }
            .fixedSize()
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
        .background(GoKeys.panel.ignoresSafeArea())
    }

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
                Image(systemName: "arrow.up.right")
                    .font(.system(size: GoKeys.t(10), weight: .bold))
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
/// the thing to do first, then how.
struct HelpView: View {
    private struct Point: Hashable {
        let lead: String
        let text: String
    }

    private struct Topic: Identifiable {
        let icon: String
        let title: String
        let points: [Point]
        var id: String { title }
    }

    /// The cards' width.
    private static var column: CGFloat { GoKeys.s(560) }
    /// The cards and their margins: the window's width to open at.
    static var width: CGFloat { column + GoKeys.section * 2 }

    private static func point(_ lead: String, _ text: String) -> Point { Point(lead: lead, text: text) }

    private static let topics: [Topic] = [
        Topic(icon: "dot.radiowaves.left.and.right", title: "Connecting", points: [
            point("Pair once.", pairing),
            point("Then it connects by itself.", "The keyboard button's light is green when connected, amber while connecting and red when not."),
            point("No keyboard yet?", "The Layers tab needs one to read the sound from: its Connect keyboard button opens the keyboards, as the keyboard button does."),
            point("Channel 1,", "unless you pick another from the keyboard button."),
        ]),
        Topic(icon: "magnifyingglass", title: "Finding sounds", points: [
            point("Browse", "a bank or category in the tree, or All sounds, Favourites or Recent."),
            point("Search", "finds sounds by name in whatever is listed."),
            point("\(Wording.tap) a sound", "to send it to the keyboard\(Wording.steps)."),
            point("Star a sound", "to keep it in Favourites."),
        ]),
        Topic(icon: "pianokeys", title: "Splits and layers", points: [
            point("Each lane is a part:", "a sound on its own keys, up to four, with its octave if it's shifted (Oct +1). The lit one is selected: the sound you pick goes to it."),
            point("Drag a lane's ends", "to set its keys, or its middle to move it. Side by side, parts split the keyboard; over the same keys, they layer."),
            point("Add part", "adds a part on every key, over the others, which stay as they are: drag its ends to give it its own keys. Remove, in a lane's menu, gives its keys to a neighbour."),
            point("The speaker", "on a lane mutes its part, and unmutes it: a round button on the lit lane, just the icon on the others. Muted lanes fade."),
            point("The headphones", "on a lane solo its part: only it is heard, the other lanes fade. Click again, or another part's, to hear them. A solo lasts until the app quits."),
            point("Copy Settings to,", "in a lane's menu, gives another part this one's Part-tab settings (level, tuning, glide …): not its sound, layers or keys."),
            point("Back to one sound,", "in the menu on the preset's name, keeps only the selected part, on every key."),
            point("\(Wording.doubleTap) a lane", "to edit its part."),
        ]),
        Topic(icon: "slider.horizontal.3", title: "Editing a part", points: [
            point("EDIT,", "on the lit lane, opens the Edit panel for its part."),
            point("Part:", "how you play this part: level, pan, octave, mono and glide, tuning (with stretch tuning and analog feel), offsets on the sound's filter, envelope and vibrato, with a line saying which effect it plays through and its sends, which opens Effects. Kept when you pick another sound; Sound's leaves a setting to the sound until you set it."),
            point("Layers:", "a pad for each layer (Roland calls them tones), since each has its own wave, pitch, filter and amp, its own LFOs and step LFO: an arrow runs from the one picked to its blocks, and its path runs on into the whole sound's Mix. \(Wording.tap) a block to show its settings below; \(Wording.menu) it to reset it."),
            point("Whole sound:", "the Mix, Roland's Tone Mix Table: how the layers combine (in pairs, through the booster or ring modulation, or picked by velocity), and every layer's keys and velocities as lanes to drag, all four over one keyboard; and Modulation: what the keyboard's red pad moves as you hold it (its modulation builds up wherever you touch; the amounts set how far and which way), and which layers follow it. Both pads bend the pitch, up or down from their middle, as far as Bend range in the Part tab; holding the red one also builds up the modulation."),
            point("The sound's other routes", "are under the red pad's, a card each: what drives it (velocity, key position, an LFO, an envelope, the silver pad, the sustain pedal …), up to four things it moves, how far, and for each layer Off, On or Reverse (the other way). Add Route starts one while the sound has a route free; Remove takes one away."),
            point("A layer's pad", "has a power icon (faded while it's off) and headphones to play it alone; beneath its wave, its keys; its menu also copies, pastes or resets it. All edits every playing layer at once: a knob moves each by the same amount."),
            point("Playing a layer alone", "lasts while you shape it, so you hear only the layer you're changing; switching a layer on or off brings the others back."),
            point("Its wave:", "‹ and › step through the keyboard's waves; Choose… lists them all, to search by name."),
            point("The step LFO's bars", "are its steps, up or down from the middle: drag across them to draw a pattern."),
            point(Wording.hover, "to see what it does to the sound."),
            point("Playing it:", "key follow brightens a layer up the keys; velocity makes it brighter or louder the harder you play, along its curve: each curve is drawn in its menu, from Linear to Reverse S, or Fixed to ignore how hard you play."),
            point("Changed settings", "show a red ring; the tab's Reset puts it back: Reset Part the part's settings, Reset All Layers the sound's layers, mix and modulation, Reset All both."),
            point("Compare,", "beside Reset: hold it to hear the sound as it was made, without your changes; let go to hear them again."),
            point("Changed:", "every setting you've changed, of the part and of each layer (Layer 2 · Filter · Cutoff, Layer 2 · Wave), with its value, to put back one at a time; its Reset All puts back all of them."),
        ]),
        Topic(icon: "square.stack", title: "Presets", points: [
            point("A preset keeps everything:", "the parts, their sounds, keys and edits."),
            point("Save one", "from the menu on its name, at the top left; once it's changed, Save updates it."),
            point("Play a set:", "presets are in the tree, in order\(Wording.steps)."),
            point("New,", "in the same menu, starts again from one part playing 88StageGrand, every setting the keyboard's own; a sound's menu starts one with that sound. Revert to Saved throws a preset's changes away. Before you leave unsaved changes, the app asks whether to save them."),
        ]),
        Topic(icon: "wand.and.rays", title: "Effects", points: [
            point("Effects,", "beside the keyboard button at the top, opens its own window (keep it open while you play and pick sounds). It shows how each part's sound flows: from the part, through Effect 1, Effect 2 or no effect, then the Keyboard effect, then out, as it is and through the chorus and reverb. A line joins each part to its effect; faded blocks do nothing as things are."),
            point("\(Wording.tap) a block", "to set it below: a part's effect and its reverb and chorus sends (\(Wording.menu) a part to pick its effect), or an effect's type and settings."),
            point("Effect 1 and Effect 2", "are multi-effects that parts pick between; the Keyboard effect comes after them, on every part. Sound's plays the effect the first part's sound comes with."),
            point("Wiring,", "over the flow: Split, as the keyboard has them (Effect 1 and 2 side by side, then the Keyboard effect); or Chain, Effect 1, then 2, then 3, one after another, for stacking effects on one sound (a drive, a rotary, a delay). In a chain a part joins at the effect it's set to and goes on through the rest: Effect 1 hears all three, Effect 2 the last two, Effect 3 only the last."),
            point("Or pick one of 47 types,", "in groups: filters (a step filter, wah, a talking vowel filter); tone and dynamics (equalizer, isolator, compressor, limiter …); modulation (phasers, choruses, Space-D, tremolo, a step pan, rotaries …); drive and amps; delays (long, analog, shuffled, reversed …), reverb and a piano's string resonance; and pitch shifters for harmonies. Its settings follow in cards."),
            point("A slicer's, step filter's or step pan's", "16 steps are bars to draw, as the step LFO's: drag across them."),
            point("Controls", "move an effect's settings while you play: up to four, each from the red pad, bend (either pad: both bend the pitch) or the sustain pedal, moving one of the settings the type lets a control move (a rotary's speed, a delay's feedback, a drive …) by an amount, up or down. A setting set to a note value (1/8 …) doesn't move; a switch, such as a rotary's Slow/Fast, flips each time the pad passes halfway (hold for fast, again for slow). Bend works both ways: right as the amount says, left the other way; with the part's Bend range at 0 it moves only the effect, not the pitch. The controls listen on the first part through the effect."),
            point("The keyboard's own Func + red pads", "switch the Keyboard effect on and off and change one of its settings. The type you picked stays, but the app doesn't see the change."),
            point("Two sends to the reverb and chorus:", "a part's own (Reverb and Chorus, on its block) send the part as it is before its effect; an effect's own (in its Output settings) send what comes out of it, such as the echoes of a delay. They add up. An effect's start at 0, as the keyboard has them; a line runs from an effect that sends."),
            point("A part's sends scale its layers':", "each layer of a sound has its own dry, chorus and reverb levels (Layers, Amp, Sends), and a part's Reverb and Chorus only pass on what they send. Many sounds' layers send nothing to the chorus, so turning a part's Chorus up sets every layer's to full, except one you've set yourself."),
            point("Reverb and Chorus", "are shared by every part (the reverb can be a Delay, for echoes). Switch them on or off in their settings."),
        ]),
        Topic(icon: "gearshape", title: "The keyboard button", points: [
            point("Keyboards", "to connect, the MIDI channel, and the tempo that synced LFOs and delays follow."),
            point("Seamless switching:", "notes you're holding keep their sound when you pick another."),
        ]),
        Topic(icon: "textformat.size", title: "The look", points: [
            point("Text Size,", "in the View menu: Compact or Comfortable (⌘− and ⌘=)."),
            point("Theme,", "in the View menu: the keyboard's red body round the panels, or dark."),
        ]),
    ]

    private static let pairing: String = {
        #if os(macOS)
        "In Audio MIDI Setup: Window › Show MIDI Studio › Configure Bluetooth."
        #else
        "Tap the keyboard button at the top right, then Pair keyboard…"
        #endif
    }()

    /// A shortcut: its keys, and what it does.
    private struct Shortcut: Hashable {
        let keys: [String]
        let action: String
    }

    private static let shortcuts = [
        Shortcut(keys: ["⌘", "F"], action: "Search"),
        Shortcut(keys: ["esc"], action: "Clear the search"),
        Shortcut(keys: ["↑"], action: "Previous sound or preset (or ⌘←)"),
        Shortcut(keys: ["↓"], action: "Next sound or preset (or ⌘→)"),
        Shortcut(keys: ["⌘", "1–4"], action: "Select a part"),
        Shortcut(keys: ["⌥", "⌘", "1–4"], action: "Mute or unmute a part"),
        Shortcut(keys: ["⌘", "E"], action: "Open or close the Edit panel"),
        Shortcut(keys: ["⌘", "N"], action: "New"),
        Shortcut(keys: ["⌘", "S"], action: "Save the preset"),
        Shortcut(keys: ["⇧", "⌘", "S"], action: "Save as a new preset"),
        Shortcut(keys: ["⌘", "−"], action: "Smaller text (Compact)"),
        Shortcut(keys: ["⌘", "="], action: "Bigger text (Comfortable)"),
        Shortcut(keys: ["⌘", "?"], action: "This help"),
    ]

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: GoKeys.section) {
                HStack(spacing: GoKeys.page) {
                    AppBadge(size: GoKeys.s(44))
                    VStack(alignment: .leading, spacing: GoKeys.tight) {
                        #if os(iOS)
                        // The Mac's window has it in its title bar.
                        Text("Go:Voices Help").goKeys(.title)
                        #endif
                        Text(Wording.tagline).goKeys(.detail, color: GoKeys.dim)
                    }
                    Spacer(minLength: 0)
                    DoneButton()
                }
                ForEach(Self.topics) { topic in
                    Card(title: topic.title, icon: topic.icon) {
                        Rows {
                            ForEach(topic.points, id: \.self) { point in
                                Text("\(Text(point.lead).fontWeight(.semibold).foregroundStyle(GoKeys.text)) \(point.text)")
                                    .font(GoKeysText.row.font)
                                    .foregroundStyle(GoKeys.dim)
                                    .lineSpacing(GoKeys.s(3))
                                    .fixedSize(horizontal: false, vertical: true)
                                    .padding(GoKeys.page)
                            }
                        }
                    }
                }
                #if os(macOS)
                Card(title: "Shortcuts", icon: "command") {
                    Rows {
                        ForEach(Self.shortcuts, id: \.self) { shortcut in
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
                #endif
            }
            .frame(maxWidth: Self.column, alignment: .leading)
            .padding(.horizontal, GoKeys.section)
            .padding(.top, GoKeys.section)
            .padding(.bottom, GoKeys.section)
            .frame(maxWidth: .infinity)
        }
        .background(GoKeys.panel)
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
                RoundedRectangle(cornerRadius: GoKeys.radius).strokeBorder(GoKeys.line, lineWidth: 1)
            }
    }
}
