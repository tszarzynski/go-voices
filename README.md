# Go:Voices

Browse, search and pick any of the ~1,380 sounds a Roland GO:KEYS can play over MIDI (its JUNO-DS patches and the GM2 set), and send the pick to the keyboard over Bluetooth MIDI. Runs on the Mac (iPhone and iPad are parked for now).

![Go:Voices on the Mac: the preset Dorian 1 Bass, edited, with Save and the Effects and keyboard buttons; two parts of Unplug it! above the keys, part 1 on every key in silver and part 2, up to F5, lit amber with its star and EDIT; the tree of banks and the sound list; and the Edit panel's Layers tab, its layer pads over the diagram of blocks (wave, pitch, filter, amp, the LFOs, the step LFO, mix and modulation) with the wave's settings beneath](docs/images/go-voices-mac.png)

The sound list comes from [GO:Plus](https://github.com/waldt/goplus)'s `GO-sounds.md` (see [Acknowledgements](#acknowledgements)). Selecting a sound sends bank select (CC 0 / CC 32) and a program change on the chosen channel (default 1).

## Download (Mac)

Test builds are on the [Releases](https://github.com/tszarzynski/go-voices/releases) page, one for each tagged version. They run on Apple silicon and Intel Macs with macOS 15 or later.

They aren't notarised by Apple, so macOS blocks the app the first time. Unzip it, move **GoVoices** to Applications and open it once, then in System Settings › Privacy & Security choose **Open Anyway**. Or, in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/GoVoices.app
```

## What it does

- **Browse and search** the sounds by bank and category, with favourites and recents. On the Mac, ↑ and ↓ (or ⌘← and ⌘→) step through the list.
- **Arrangement**, across the top, the centre of the app: up to four parts, each a whole sound on its own keys, one numbered lane each, showing its keys and its octave if shifted, with a speaker to mute it (a round button on the selected lane, just the icon on the others). The selected part's lane is lit amber like the keyboard's display and twice as tall, with its sound's star and EDIT; the others are silver pads. ⌘1 to ⌘4 select a part on the Mac, and ⌥⌘1 to ⌥⌘4 mute or unmute it. Drag either end of a lane to set its keys, or its middle to move it: side by side the parts split the keyboard, overlapping they layer. Add part, under the lanes, adds a part on every key, over the others, which stay as they are; Remove, in a lane's menu, gives its keys to a neighbour. **Copy Settings to**, in the same menu (right-click), gives another part this one's Part-tab settings: not its sound, layers or keys. Back to One Sound, in the preset's menu, keeps only the selected part. Tap a lane to pick sounds for that part; double-tap it to edit it. The keys of a layer, in the Layers tab, are set the same way.
- **Edit panel**, beside the list, for the selected part (⌘E opens or closes it). It follows the part you select, and has three tabs; each tab's tooltip says what it changes, and each knob's what it does to the sound:
  - **Part**: how you play this part, kept with it when you pick another sound. Where the sound has its own, the setting starts as **Sound's**: the sound plays as it's made until you set it, and then your value is written again after each new sound.
    - Mix: level, pan;
    - Play: octave, velocity;
    - Mono: mono/poly, legato and its retrigger;
    - Glide: on or off, its time, and when, by what and from where it glides;
    - Tune: temperament and key, coarse, fine, bend range, **stretch tuning** (as a piano is tuned) and **analog feel** (slight drift, as an old synth's);
    - Filter, Envelope and Vibrato offsets, on top of the sound's own;
    - effect sends.

    Reverb and chorus for the whole keyboard are in the keyboard sheet: on/off and level, the reverb's type (the keyboard's own hall, rooms, stages, halls, or **Delay** and **Pan delay** echoes, with time and feedback), and the chorus: the keyboard's own (gentle, barely there until its Depth is raised) or the JUNO-DS's Chorus (deep and much clearer). A part hears it with its Chorus send up. So is the keyboard's **tempo**, which LFO rates and layer delays set to note values follow. Two chips in the top bar, beside the keyboard button, show the reverb and chorus: silver with their type while on (Reverb · Hall 1), red while off, like every other pad; click one to turn it on or off.
  - **Layers** edits the sound itself, and is reset when you pick another sound (keep edits in a preset). The app reads the sound from the keyboard first; with none connected, the tab says so, with **Connect keyboard**, which opens the keyboards sheet as the keyboard button does.
  - **Layers:** a **diagram of how the sound flows**: three sections joined by arrows. A **pad for each layer**, as Roland's TONE 1–4 (its **power** icon turns it on or off, faded while off; its **headphones** play it alone; **All** edits every playing layer at once), since each has its own blocks: an arrow runs from the one picked to its Wave → Pitch → Filter → Amp, with its own **LFOs** and **Step LFO** beneath, each block summing up its part and saying what it moves. The path runs on into the whole sound's **Mix**, Roland's Tone Mix Table (Roland calls the layers tones): every layer's **keys and velocities** as lanes, all four over one keyboard and grouped by pair under how the pair combines: drag a lane's end, or its middle to move both (double-click a key lane to put it back); fades taper the ends; an off layer's lane says Off, with its power switch; the layer picked's fades and exact values are in one card below; the whole sound's **velocity layers** (layers picked by their velocity ranges, or one per note at random or in turn) and how each pair of layers (1 & 2, 3 & 4) combines: apart, stacked filters, through the **booster** (drive), or **ring-modulated** (clangy, bell-like), as the JUNO-DS Parameter Guide describes its ten structures. The **Modulation** block, the whole sound's too, sits under the Mix: its four targets as a table (target and amount), the layers that follow it as four pads, and, read-only, any other routes the GO:KEYS can drive (velocity, LFOs, envelopes …). It sets what the keyboard's **red pad** (modulation, CC 1) moves (vibrato, cutoff, wah, tremolo …) and how far, for the whole sound, and which layers follow it. Both pads bend the pitch, up or down from their middle, as far as the Part tab's Bend range, and holding the red one also builds up the modulation; the Modulation block doesn't affect it. Click a block to show its settings below (right-click it for Reset <block>, which resets it on the layer selected, or every playing layer with All; the Mix and Modulation for the whole sound), one part at a time, as Roland's editors do, in cards by what they do (the main settings, how they respond to playing, the envelope drawn with its stages in order). A layer's menu copies, pastes (even from another sound) or resets it. **All layers** edits every playing layer at once: a knob moves each by the same amount; a choice sets each alike; the wave and the key and velocity ranges stay each layer's own.
    - **The parts,** as the sound flows: its **wave** (step through them or search 1,045 by name), its **gain** and **FXM** (the wave modulating itself, for grit); **Pitch** (coarse, fine, random pitch for a slightly-out feel, key follow: 0 plays one pitch on every key) and the **Pitch envelope**; **Filter** (type, cutoff, resonance, key follow, velocity and its curve, each curve drawn in its menu) and the **Filter envelope**; **Amp** (level, pan, velocity and its curve, pan follow, random and alternate pan, and a bias that fades it across the keys) and the **Amp envelope** (with whether a held note sustains or dies away). Each envelope is Roland's whole: start, attack, peak, decay, break, decay 2, sustain, release, end (the amp's starting and ending at silence), with velocity and time follow; **Layer start** (come in after a delay, or on release); **LFO 1** and **LFO 2** (wave, rate and its detune, delay and its key follow, a fade in or out, key trigger, offset, and how far each moves pitch, filter, amp and pan); the **Step LFO**, 16 steps drawn as bars, played by an LFO whose wave is Step; then its **Key range**, set by dragging on a drawn keyboard (so a sound can be split inside itself as the Combination sounds are), and its **Velocity range**, each with fades.
  - **Changed** lists every setting you've changed: the part's, named whole (Vibrato rate), and the layers', by layer and block (Layer 2 · Filter · Cutoff, Layer 2 · Wave; Layer 4 alone when it's switched on or off; the whole sound's by block, Mix · Velocity layers, Mix · Combining 1 & 2), under Part and Layers headings when there are both. Each shows its value and a button to put it back, that layer's alone; the tab's Reset All puts back all of them (in the Part tab, Reset Part puts back the part's settings; in Layers, Reset All Layers the sound's layers, mix and modulation). With nothing changed, it says so.
  - **Compare**, beside Reset: hold it to hear the part's sound as it was made, without its settings or layer edits; let go to hear them again.
- **Presets:** save the arrangement and bring it back in one tap, from Presets in the tree (each with a small map of its parts), stepped through like a setlist. **New**, first in the preset's menu (⌘N on the Mac), starts again from one part on every key playing 88StageGrand (the first sound), with the keyboard's own settings; **New with This Sound**, in a sound's menu (right-click), starts one with that sound. **Revert to Saved**, in the menu while a preset is changed, throws the changes away. Before a new preset or another one replaces unsaved changes, the app asks whether to save them (stepping through presets with the arrows asks too, while one is changed).
- **Effects**, beside the keyboard button: a window of how each part's sound flows, through Effect 1, Effect 2 or none, then the Keyboard effect, the chorus and the reverb. Pick each effect's type from 47 of the JUNO-DS's multi-effects, in groups (filters, tone and dynamics, modulation, drive and amps, delays and reverb, pitch), and its settings in cards; a slicer's, step filter's or step pan's steps are drawn as bars. Each part picks its effect and its sends; each effect has its own sends to the chorus and reverb too. Presets keep them. The keyboard's Func + red pads share the Keyboard effect (Help says how).

  ![The Effects window: parts 1 and 2 flowing through Effect 1 (a Slicer, lit) and Effect 2 (an Overdrive), then the Keyboard effect (an Auto wah), the chorus, the reverb and out; beneath, Effect 1's type in one line, its 16 steps as bars to draw with what they do beside them, and its Slicer, Trigger and Output settings in two columns](docs/images/go-voices-effects.png)

- **Seamless switching** (optional): notes you're holding keep their sound when you pick a new one.
- **Everything is kept** between launches and sent again when the keyboard connects.
- **Text size** on the Mac: View › Text Size, Comfortable (the default) or Compact; ⌘− and ⌘+ switch.
- **Theme** on the Mac: View › Theme, Red (the keyboard's body, the default) or Dark (a near-black frame and a dimmer lit lane, for long sessions).
- **Help and About**: in the Help and app menus (⌘?).

What the app writes to the keyboard, and what we found by trying it, is in [docs/go-keys-midi.md](docs/go-keys-midi.md).

## Layout

| Path | What |
|---|---|
| `catalogue/` | The sounds (`data/patches.tsv`), categories, banks, search. `no_std`. |
| `shared/` | The Crux core: the tree of places, search, selection, favourites and recents, the parts and their keys, the Edit panel's settings and their SysEx, saved settings, the view model. |
| `shared_ffi/` | BoltFFI bridge and Swift type generator. |
| `apple/` | SwiftUI app for macOS 15 (XcodeGen). iPhone and iPad are parked: their code stays, unbuilt. |
| `tools/import-sounds/` | Rebuilds `patches.tsv` from `GO-sounds.md`. |

## Building

You need a Mac with:

- Xcode 16 or later
- Rust through [rustup](https://rustup.rs) (`rust-toolchain.toml` installs the targets)
- [`just`](https://github.com/casey/just), [`xcodegen`](https://github.com/yonaskolb/XcodeGen) and [`swiftlint`](https://github.com/realm/SwiftLint) (optional): `brew install just xcodegen swiftlint`
- [`cargo-nextest`](https://nexte.st): `cargo install cargo-nextest`
- the BoltFFI CLI, this exact version: `cargo install boltffi_cli@0.30.1`

`just apple doctor` checks the Apple tools.

```sh
just                 # fmt check, clippy (pedantic + nursery), tests
just check-nostd     # catalogue and core without std
just apple build     # Swift types, BoltFFI package, Xcode project, Mac build
just apple run       # build the Mac app and open it, without Xcode
just apple test      # the shell's own tests (range dragging), on the Mac
just apple open      # generate, then open in Xcode
just import-sounds   # regenerate the catalogue (needs GO:Plus cloned next to this repo)
```

CI: `.github/workflows/checks.yml` runs `just` (formatting, lints, tests) and the `no_std` build on every branch push and pull request; `.github/workflows/mac-app.yml` builds the Mac app and publishes it as a release when `vX.Y.Z` is tagged, or by hand from the Actions tab (Run workflow) to try a build before tagging.

The Xcode project, the Swift packages and the generated types aren't committed: `just apple build` (or `just apple open`) makes them.

iPhone and iPad are parked; how to bring them back is in the plan's [iOS parked](docs/plans/go-voices.md#ios-parked-2026-12-02) section.

## Pairing

Pair the keyboard in Audio MIDI Setup (Window › Show MIDI Studio › Configure Bluetooth); the app connects to it.

## Acknowledgements

- **[GO:Plus](https://github.com/waldt/goplus)** by waldt (Apache License 2.0): the list of GO:KEYS sounds and their bank and program numbers in `GO-sounds.md`, which `tools/import-sounds` turns into `catalogue/data/patches.tsv` (what was changed is in [`catalogue/data/NOTICE`](catalogue/data/NOTICE)), and the research into what the GO keyboards accept over MIDI.
- **[GO Tone Bridge](https://github.com/madbadware/go-tone-bridge)** by madbadware (MIT License): the names of the waves the keyboard's sounds are built from (`catalogue/data/waves.tsv`, see its [`NOTICE`](catalogue/data/NOTICE)), and the knowledge that the GO:KEYS takes the JUNO-DS's whole patch map, which the Layers editor uses.
- **[Space Grotesk](https://github.com/floriankarsten/space-grotesk)**, © 2020 The Space Grotesk Project Authors, **[JetBrains Mono](https://github.com/JetBrains/JetBrainsMono)**, © 2020 The JetBrains Mono Project Authors, and **[Quicksand](https://github.com/andrew-paglinawan/QuicksandFamily)**, © 2011 The Quicksand Project Authors: all under the SIL Open Font License 1.1, bundled with their licences in `apple/GoVoices/Resources/Fonts/`.
- **[Crux](https://github.com/redbadger/crux)** by Red Badger (Apache License 2.0), for the core and its shell (the core decides everything, MIDI framing and pacing included, through [crux-midi](https://github.com/tszarzynski/crux-midi) and crux_time; the Swift shell only opens devices, moves raw packets and runs timers), and **[BoltFFI](https://crates.io/crates/boltffi)** for the Swift bridge.
- **[crux-midi](https://github.com/tszarzynski/crux-midi)**, the MIDI devices and connection handling, is its own crate, shared with chord-detector, where it was extracted from that app.

The app icon, the keyboard's round button with GO:V on it, is drawn by `apple/scripts/icon.swift` (see its first lines to run it again).

Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. This app isn't affiliated with or endorsed by Roland.
