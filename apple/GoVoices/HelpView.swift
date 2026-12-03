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

/// Room for the Mac's window buttons over the hidden title bar.
@MainActor private var titleBarRoom: CGFloat {
    #if os(macOS)
    GoKeys.s(20)
    #else
    0
    #endif
}

// MARK: - About

/// About Go:Voices: what it is, its version, and whose work it builds on.
struct AboutView: View {
    private struct Credit: Identifiable {
        let name: String
        let author: String?
        let role: String
        let url: String?
        var id: String { name }
    }

    private let credits = [
        Credit(name: "GO:Plus", author: "waldt",
               role: "The sounds, their banks and programs, and what the keyboard takes over MIDI",
               url: "https://github.com/waldt/goplus"),
        Credit(name: "GO Tone Bridge", author: "madbadware",
               role: "The waves' names, and the JUNO-DS patch map",
               url: "https://github.com/madbadware/go-tone-bridge"),
        Credit(name: "Crux", author: "Red Badger",
               role: "The core the app is built around",
               url: "https://github.com/redbadger/crux"),
        Credit(name: "Fonts", author: nil,
               role: "Quicksand, Space Grotesk and JetBrains Mono, under the SIL Open Font License",
               url: nil),
    ]

    private var version: String {
        let info = Bundle.main.infoDictionary
        let short = info?["CFBundleShortVersionString"] as? String ?? "–"
        let build = info?["CFBundleVersion"] as? String ?? "–"
        return "\(short) (\(build))"
    }

    var body: some View {
        ScrollView {
            VStack(spacing: GoKeys.section) {
                VStack(spacing: GoKeys.page) {
                    AppBadge(size: GoKeys.s(88))
                    VStack(spacing: GoKeys.tight) {
                        Text("Go:Voices")
                            .font(.ui(24, weight: .bold, relativeTo: .title, family: GoKeys.labelFace))
                            .foregroundStyle(GoKeys.selectedText)
                        Text("Version \(version)").goKeys(.readout, color: GoKeys.dim)
                    }
                    Text("Browse, arrange and shape the sounds of a Roland GO:KEYS, over MIDI: Bluetooth or USB.")
                        .goKeys(.row, color: GoKeys.dim)
                        .multilineTextAlignment(.center)
                        .frame(maxWidth: GoKeys.s(300))
                        .fixedSize(horizontal: false, vertical: true)
                }

                Card(title: "Built on") {
                    Rows {
                        ForEach(credits) { row($0) }
                    }
                }

                Text("Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. Go:Voices isn't affiliated with or endorsed by Roland.")
                    .goKeys(.detail, color: GoKeys.dim)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.horizontal, GoKeys.section)
            .padding(.top, GoKeys.section + titleBarRoom)
            .padding(.bottom, GoKeys.section)
        }
        .overlay(alignment: .topTrailing) { DoneButton().padding(GoKeys.page) }
        .background(GoKeys.panel)
    }

    @ViewBuilder
    private func row(_ credit: Credit) -> some View {
        let content = HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                HStack(alignment: .firstTextBaseline, spacing: GoKeys.tight) {
                    Text(credit.name).goKeys(.name)
                    if let author = credit.author {
                        Text("by \(author)").goKeys(.detail, color: GoKeys.dim)
                    }
                }
                Text(credit.role).goKeys(.detail, color: GoKeys.dim)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
            if credit.url != nil {
                Image(systemName: "arrow.up.right")
                    .font(.system(size: GoKeys.t(10), weight: .bold))
                    .foregroundStyle(GoKeys.dim)
            }
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.page)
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

    private static func point(_ lead: String, _ text: String) -> Point { Point(lead: lead, text: text) }

    private static let topics: [Topic] = [
        Topic(icon: "dot.radiowaves.left.and.right", title: "Connecting", points: [
            point("Pair once.", pairing),
            point("Then it connects by itself.", "The keyboard button's light is green when connected, amber while connecting and red when not."),
            point("No keyboard yet?", "The Layers tab needs one to read the sound from: its Connect keyboard button opens the keyboards, as the keyboard button does."),
            point("Channel 1,", "unless you pick another in the keyboard sheet."),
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
            point("The speaker", "on a lane mutes its part, and unmutes it: a round button on the lit lane, just the icon on the others. Muted lanes fade. Mutes last until the app quits, and aren't kept in presets."),
            point("Copy Settings to,", "in a lane's menu, gives another part this one's Part-tab settings (level, tuning, glide …): not its sound, layers or keys."),
            point("Back to one sound,", "in the menu on the preset's name, keeps only the selected part, on every key."),
            point("\(Wording.doubleTap) a lane", "to edit its part."),
        ]),
        Topic(icon: "slider.horizontal.3", title: "Editing a part", points: [
            point("EDIT,", "on the lit lane, opens the Edit panel for its part."),
            point("Part:", "how you play this part: level, pan, octave, mono and glide, tuning (with stretch tuning and analog feel), offsets on the sound's filter, envelope and vibrato, and effect sends with the multi-effect it plays through. Kept when you pick another sound; Sound's leaves a setting to the sound until you set it."),
            point("Layers:", "a pad for each layer (Roland calls them tones), since each has its own wave, pitch, filter and amp, its own LFOs and step LFO: an arrow runs from the one picked to its blocks, and its path runs on into the whole sound's Mix. \(Wording.tap) a block to show its settings below; \(Wording.menu) it to reset it."),
            point("Whole sound:", "the Mix, Roland's Tone Mix Table: how the layers combine (in pairs, through the booster or ring modulation, or picked by velocity), and every layer's keys and velocities as lanes to drag, all four over one keyboard; and Modulation: what the keyboard's red pad moves as you hold it (its modulation builds up wherever you touch; the amounts set how far and which way), and which layers follow it. Both pads bend the pitch, up or down from their middle, as far as Bend range in the Part tab; holding the red one also builds up the modulation."),
            point("A layer's pad", "has a power icon (faded while it's off) and headphones to play it alone; beneath its wave, its keys; its menu also copies, pastes or resets it. All edits every playing layer at once: a knob moves each by the same amount."),
            point(Wording.hover, "to see what it does to the sound."),
            point("Playing it:", "key follow brightens a layer up the keys; velocity makes it brighter or louder the harder you play."),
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
        Topic(icon: "gearshape", title: "The keyboard sheet", points: [
            point("Keyboards", "to connect, the MIDI channel, the reverb and chorus every part shares (the reverb can be a Delay, for echoes), the multi-effects, and the tempo that synced LFOs follow."),
            point("Effect 1 and Effect 2", "are multi-effects that parts pick between (a part's Effect, in its Effect sends). Sound's plays the effect the part's sound comes with; or pick a filter, phaser, flanger, chorus, tremolo, auto pan, slicer, rotary, overdrive, distortion, delay or tape echo and set it there. The Keyboard effect comes after them, on every part."),
            point("Seamless switching:", "notes you're holding keep their sound when you pick another."),
            point("Reverb and Chorus,", "beside the keyboard button, are silver with their type while on and red while off. \(Wording.tap) one to turn it on or off; its type and level are in this sheet."),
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
                        Text("Go:Voices Help").goKeys(.title)
                        Text("Pick, arrange and shape the GO:KEYS's sounds.").goKeys(.detail, color: GoKeys.dim)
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
            .frame(maxWidth: GoKeys.s(560), alignment: .leading)
            .padding(.horizontal, GoKeys.section)
            .padding(.top, GoKeys.section + titleBarRoom)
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
