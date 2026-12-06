# Go:Voices

A Mac app for the Roland GO:KEYS. The keyboard's panel reaches only a fraction of what's inside it: over MIDI it can play about 1,414 sounds, including its JUNO-DS patches, the full GM2 set and 33 drum kits. Go:Voices lets you browse and search them all. Pick one and the keyboard switches to it over Bluetooth MIDI. You can also split or layer up to four sounds, edit each one down to its layers and waves, and set up the effects.

It runs on the Mac. The iPhone and iPad versions are on hold for now.

![Go:Voices on the Mac: the 808 Kit Whole preset with Monster Bass on part 1, the sidebar of banks and tags with TB-303 open, and its 25 sounds listed by category, each with its tags beside it](docs/images/go-voices-mac.png)

Picking a sound sends a bank select (CC 0 and CC 32) and a program change on the chosen channel, which is channel 1 unless you change it. The list of sounds comes from [GO:Plus](https://github.com/waldt/goplus) (see [Acknowledgements](#acknowledgements)).

## Download (Mac)

Each version is on the [Releases](https://github.com/tszarzynski/go-voices/releases) page. It runs on Macs with Apple silicon or Intel and macOS 15 or later.

The app isn't notarised by Apple, so macOS blocks it the first time you open it. To open it anyway:

1. Unzip it and move **GoVoices** to Applications.
2. Open it once. macOS won't let it run.
3. In System Settings › Privacy & Security, click **Open Anyway**.

Or run this in Terminal instead:

```sh
xattr -dr com.apple.quarantine /Applications/GoVoices.app
```

## What it does

### Browse and search

Find sounds by bank and category, and keep your favourites and recent picks close at hand. On the Mac, ↑ and ↓ (or ⌘← and ⌘→) step through the list.

- **Tags.** Every sound's waves were read from the keyboard. Each sound is tagged by the machine its waves come from (TB-303, Juno, Jupiter-8, SH-101 & SH-2, Moog, Oberheim, Prophet-5, D-50, JD-800, TR-808 & 909) and by the kind of sound it is (super saw, saw, square, sine, triangle, noise, pad, vocal). Pick a tag in the sidebar to see its sounds. Each sound in the list shows its first few tags.
- **Search** looks at names and categories first, then at the waves a sound uses and its tags. Type "303" and you'll find every sound built on TB-303 waves, whatever it's called.
- **More Like This** (right-click a sound) lists the sounds built from the same waves, closest first.
- **Silent sounds.** Six JUNO-DS sounds (87·72·059–064) use only waves the GO:KEYS doesn't have, so they make no sound. They're dimmed and marked in the list.

### Arrangement

The arrangement runs across the top of the window. It holds up to four parts, each playing its own sound on its own range of keys, with one lane per part.

- **The selected part** is lit amber like the keyboard's display and drawn twice as tall, with the sound's star and an EDIT button. The other parts are silver.
- **Keys.** Drag either end of a lane to change its range, or drag its middle to move it. Parts side by side split the keyboard; parts that overlap play together as a layer.
- **Select, mute and solo.** ⌘1 to ⌘4 select a part. The speaker on each lane mutes it (⌥⌘1 to ⌥⌘4). When there's more than one part, the headphones play just that part and fade the others; click them again to bring the others back.
- **Pick and edit.** Click a lane to choose sounds for that part. Double-click it to edit it.
- **Add Part**, under the lanes, adds a part across the whole keyboard, layered over the others. **Remove**, in a lane's right-click menu, gives its keys to a neighbour.
- **Copy Settings to**, in the same menu, copies this part's Part tab settings to another part. Its sound, layers and keys stay behind. **Back to One Sound**, in the preset's menu, keeps only the selected part.

### Edit panel

The Edit panel sits beside the sound list and edits the selected part. ⌘E shows or hides it. On the Mac it has two tabs, **Part** and **Changed**. The sound's layers and drum kits are edited in windows of their own, described below. Hover over a tab or a knob to see what it does.

#### Part

These settings are about how you play the part, so they stay when you pick another sound. Where a sound has its own value for a setting, the setting shows **Sound's**, and the sound plays as it was made until you change it.

- **Mix:** level and pan
- **Play:** octave and velocity
- **Mono:** mono or poly, legato, and whether legato notes retrigger
- **Glide:** on or off, how long it takes, and when, how and from where it glides
- **Tune:** temperament and its key, coarse and fine tuning, bend range, **stretch tuning** (the way pianos are tuned) and **analog feel** (a slight drift, like an old synth)
- **Offsets** to the sound's filter, envelope and vibrato
- **Effect sends**

#### Layers Editor

The Layers Editor edits the sound itself. Your edits are reset when you pick another sound, so save a preset to keep them.

It opens in its own window, so you can keep it beside the main one while you play. Open it with **Open Layers Editor** on the Part tab (the button also says how many settings you've changed), with ⌘L, or from the Window menu. It always shows the part you're editing, named as on its lane, and has its own **Compare** and **Reset All Layers** buttons. If the part plays a drum kit, you get the Drum Kit Editor instead.

The app reads the sound from the keyboard before you edit it, so the keyboard needs to be connected.

![The Layers Editor on part 1's Monster Bass, with Compare and Reset All Layers; its four layer pads and All; the Wave, Pitch, Filter and Amp blocks with the LFOs and Step LFO, Mix and Modulation; and below, the selected wave's waveform with its gain and FXM](docs/images/go-voices-layers-editor.png)

The editor draws the sound as a diagram of how it flows, in three sections:

1. **The layers.** A pad for each of the sound's layers (Roland calls them TONE 1–4). The power icon turns a layer on or off, the headphones play it on its own, and **All** edits every playing layer at once. A layer's menu copies, pastes (even from another sound) or resets it.
2. **The selected layer's path:** Wave → Pitch → Filter → Amp, with its LFOs and Step LFO below. Each block sums up what it's doing.
3. **Mix and Modulation** for the whole sound.

Click a block to show its settings underneath, grouped into cards. Right-click a block to reset it.

- **Wave:** step through all 1,045 waves or search them by name, and set the wave's gain and FXM (the wave modulating itself, for grit).
- **Pitch:** coarse and fine tuning, random pitch for a slightly-off feel, key follow, and the pitch envelope.
- **Filter:** type, cutoff, resonance, key follow, velocity and its curve (each curve is drawn in its menu), and the filter envelope.
- **Amp:** level, pan, velocity and its curve, pan key follow, random and alternating pan, a bias that fades the layer across the keyboard, and the amp envelope, which decides whether a held note sustains or dies away. The layer's sends set how much of it is heard dry and how much goes to the chorus and the reverb; the part's Chorus and Reverb sends scale them.
- **Envelopes** have every stage Roland gives them: start, attack, peak, decay, break, decay 2, sustain, release and end, plus velocity and time follow.
- **Layer start:** bring the layer in after a delay, or when you let go of the key.
- **LFO 1 and 2:** wave, rate and its detune, delay, fade in or out, key trigger, offset, and how much each one moves pitch, filter, amp and pan.
- **Step LFO:** 16 steps you draw as bars, played by an LFO set to the Step wave.
- **Key and velocity ranges**, with fades, set by dragging. A sound can even be split inside itself.
- **Mix** (Roland's Tone Mix Table) shows every layer's key and velocity range as lanes over one keyboard. Here you set up velocity layers (chosen by how hard you play, at random, or in turn) and choose how each pair of layers combines: separately, with their filters stacked, through the **booster** (drive), or **ring-modulated** (clangy and bell-like).
- **Modulation:** choose what the keyboard's red pad (CC 1) moves (vibrato, cutoff, wah, tremolo …), how far, and which layers follow it. Below are the sound's other routes. For each one, choose what drives it (velocity, key position, an LFO, an envelope, the silver pad, the sustain pedal …), up to four things it moves and by how much, and whether each layer follows it (On, Off or Reverse). You can add a route while there's a free one.

With **All** selected, a knob moves every playing layer by the same amount and a choice sets them all alike. Waves and ranges stay separate for each layer.

#### Drum Kit Editor

When the part plays a drum kit, **Open Drum Kit Editor** on the Part tab (or ⌘L) opens the Drum Kit Editor in its own window.

![The Drum Kit Editor on part 1's 808 Kit, with Follow Keys, Compare and Reset Drum Kit; the kit's keys laid out like the keyboard, each named after its drum, with C2 selected; below, C2 · 808 Kick 2 with Copy, Paste and Reset, its four wave cards, and its Sound and Filter cards](docs/images/go-voices-drum-kit.png)

- **Keys.** The kit's keys run across the top, laid out like the keyboard, with each drum's name written along its key. Scroll them with the mouse wheel. When you hit a key on the keyboard, the editor jumps to it; turn **Follow Keys** off to stay on the key you're editing. A number on a key is its choke group.
- **Waves.** Each key plays up to four waves, shown as cards. Turn each one on or off, step through the waves or pick one by name, and set its level, tuning and pan. With **Waves by velocity** on, you also set the softest and hardest hit each wave plays at. Waves the GO:KEYS doesn't have are marked as missing.
- **Key settings**, two cards to a row: Sound (level, pitch, pan), Filter, the amp, filter and pitch envelopes (each drawn as a graph), Hits, Random (pitch and pan) and Sends. Hits sets the key's **choke group** (and names the keys that cut each other off), what a second hit does while the first still rings, one-shot, and whether a held key sustains.
- **Copy and paste** a whole key, within a kit or into another one. **Reset** a key or the whole kit. Hold **Compare** to hear the kit as it was made.
- The Part tab shows only what works for a kit, so mono, glide, vibrato and scale tunings are hidden.

**Kits:** the JUNO-DS's 19 preset kits and five of its DS kits, in their own bank, plus GM2's nine. Some kits have gaps, because the GO:KEYS lacks some of their waves. Presets fill those gaps:

- **808 Kit Whole**
- **909 Kit Rebuilt**, with its toms, clap, rim and hi-hats rebuilt the way the 909 made them
- **808 Kit Long**, the 808 drums with a long 808 bass from C4 to C6
- **Lo-fi Kit**
- **EDM Kit 1 Whole**
- **Drum&Bs Kit Whole**

#### Changed

The Changed tab lists every setting you've changed: on the part, on each layer and on a kit's keys. Each one is named in full (Layer 2 · Filter · Cutoff, Mix · Combining 1 & 2) and shows its value, with a button to put it back.

- **Reset**, in each tab, puts a whole group back: Reset Part, Reset All Layers, Reset All.
- **Compare**, beside Reset: hold it to hear the sound as it was made, and let go to hear your changes again.

### Effects

The **Effects** button, beside the keyboard button, opens a window that shows how each part's sound flows: through Effect 1, Effect 2 or neither, then through the Keyboard effect, the chorus and the reverb.

![The Effects window: parts 1 and 2 flowing through Effect 1 (a Slicer, selected) and Effect 2 (an Overdrive), then the Keyboard effect (an Auto Wah), the chorus, the reverb and out; below, the Slicer's 16 steps as bars to draw, and its settings in two columns](docs/images/go-voices-effects.png)

- **Split or Chain.** In Split, Effect 1 and Effect 2 sit side by side and both feed the Keyboard effect, which is how the keyboard itself is wired. In Chain, all three run one after another, and each part joins at the effect it's set to: Effect 1 goes through all three, Effect 2 through the last two.
- **47 effect types** from the JUNO-DS, in groups: filters, tone and dynamics, modulation, drive and amps, delays and reverb, and pitch. Their settings are laid out in cards. Step effects (slicer, step filter, step pan) have bars you draw.
- **Controls.** Each effect can have up to four. A control lets the red pad, bend (either pad) or the sustain pedal move one of the effect's settings as you play, like a rotary's speed or a delay's feedback. Bend works in both directions; set a part's bend range to 0 and bend moves only the effect.
- **Sends.** Each part picks its effect and sets its sends, and each effect has its own sends to the chorus and reverb. A part's sends scale what its sound's layers send, so turning up a part's Chorus also opens up layers that send none.
- **Reverb and chorus** are shared by every part. Click their blocks to turn them on or off and to set their level and type. The reverb has halls, rooms and stages, plus **Delay** and **Pan Delay** echoes. The chorus is either **GM2**, the keyboard's gentle one, or **Juno**, the JUNO-DS's deeper one.
- On the keyboard, **Func + the red pads** change the Keyboard effect too. Help explains how.

### Presets

A preset saves the whole arrangement, so you can bring it back with one click. Presets are in the sidebar, each with a small map of its parts, and you can step through them like a setlist.

- **New** (⌘N) starts fresh, with one part playing 88StageGrand and the keyboard's own settings. **New with This Sound**, in a sound's menu, starts with that sound instead.
- **Revert to Saved** throws away a preset's changes. Before unsaved changes are replaced, the app asks whether to save them.
- A preset keeps the parts, with their sounds, keys and edits, and the effects.

### Also

- **Held notes keep their sound** when you pick a new one. The app turns on the keyboard's own Patch Remain setting for this.
- **Everything is remembered** between launches, and sent again when the keyboard connects.
- **Tempo**, in the keyboard sheet: synced LFO rates and layer delays follow it.
- **Keys**, in the keyboard sheet: velocity (Real or Fixed), its curve, master tune and transpose. They're read from the keyboard and changed on it directly. They belong to the keyboard, so presets don't keep them.
- **Text size** (View › Text Size: Comfortable or Compact, ⌘− and ⌘+) and **theme** (View › Theme: Red, like the keyboard's body, or Dark).
- **Help and About** are in the Help and app menus (⌘?).

[docs/go-keys-midi.md](docs/go-keys-midi.md) describes what the app sends to the keyboard and what we learned by trying it.

## Layout

| Path | What |
|---|---|
| `catalogue/` | The sounds and their data: `data/patches.tsv`, the drum kits read from the keyboard (`data/kits.tsv`) and the waves each sound plays (`data/sound-waves.tsv`). Also categories, banks, tags and search. `no_std`. |
| `shared/` | The Crux core: the sidebar's places, search, selection, favourites and recents, the parts and their keys, every editor's settings and their SysEx, saved settings, and the view model. |
| `shared_ffi/` | The BoltFFI bridge and the Swift type generator. |
| `apple/` | The SwiftUI app for macOS 15 (XcodeGen). The iPhone and iPad code is kept but not built. |
| `tools/import-sounds/` | Rebuilds `patches.tsv` from GO:Plus's `GO-sounds.md`. |
| `tools/probes/sounds.py` | Reads every sound's layers and waves from a connected keyboard into `sound-index.json` (about 13 minutes). `tools/catalogue/sound_waves.py` then turns that into `sound-waves.tsv`. |

## Building

You need a Mac with:

- Xcode 16 or later
- Rust, through [rustup](https://rustup.rs) (`rust-toolchain.toml` installs the targets)
- [`just`](https://github.com/casey/just), [`xcodegen`](https://github.com/yonaskolb/XcodeGen) and, optionally, [`swiftlint`](https://github.com/realm/SwiftLint): `brew install just xcodegen swiftlint`
- [`cargo-nextest`](https://nexte.st): `cargo install cargo-nextest`
- the BoltFFI CLI, at exactly this version: `cargo install boltffi_cli@0.30.1`

`just apple doctor` checks that the Apple tools are in place.

```sh
just                 # format check, clippy (pedantic + nursery) and tests
just check-nostd     # build the catalogue and core without std
just apple build     # Swift types, BoltFFI package, Xcode project, Mac build
just apple run       # build the Mac app and open it, without Xcode
just apple test      # the shell's own tests (range dragging), on the Mac
just apple open      # generate everything, then open it in Xcode
just import-sounds   # rebuild the catalogue (needs GO:Plus cloned next to this repo)
```

The Xcode project, the Swift packages and the generated types aren't committed: `just apple build` (or `just apple open`) makes them.

CI runs two workflows:

- `.github/workflows/checks.yml` runs `just` and the `no_std` build on every push and pull request.
- `.github/workflows/mac-app.yml` builds the Mac app and publishes it as a release when a `vX.Y.Z` tag is pushed. To try a build before tagging, run it by hand from the Actions tab (Run workflow).

The iPhone and iPad versions are on hold. The plan's [iOS parked](docs/plans/go-voices.md#ios-parked-2026-12-02) section explains how to bring them back.

## Pairing

Pair the keyboard in Audio MIDI Setup: choose Window › Show MIDI Studio, then Configure Bluetooth. After that, the app connects to it on its own.

## Acknowledgements

- **[GO:Plus](https://github.com/waldt/goplus)** by waldt (Apache License 2.0), for the research into what the GO keyboards accept over MIDI, and for `GO-sounds.md`, the list of GO:KEYS sounds with their bank and program numbers. `tools/import-sounds` turns it into `catalogue/data/patches.tsv`; what was changed is listed in [`catalogue/data/NOTICE`](catalogue/data/NOTICE).
- **[GO Tone Bridge](https://github.com/madbadware/go-tone-bridge)** by madbadware (MIT License), for the names of the waves the keyboard's sounds are built from (`catalogue/data/waves.tsv`, see its [`NOTICE`](catalogue/data/NOTICE)), and for finding that the GO:KEYS takes the JUNO-DS's whole patch map, which the Layers Editor relies on.
- **[Space Grotesk](https://github.com/floriankarsten/space-grotesk)** (© 2020 The Space Grotesk Project Authors), **[JetBrains Mono](https://github.com/JetBrains/JetBrainsMono)** (© 2020 The JetBrains Mono Project Authors) and **[Quicksand](https://github.com/andrew-paglinawan/QuicksandFamily)** (© 2011 The Quicksand Project Authors), all under the SIL Open Font License 1.1. They're bundled with their licences in `apple/GoVoices/Resources/Fonts/`.
- **[Crux](https://github.com/redbadger/crux)** by Red Badger (Apache License 2.0) for the app's architecture. The Rust core makes every decision, MIDI framing and pacing included (through [crux-midi](https://github.com/tszarzynski/crux-midi) and crux_time). The Swift shell only opens devices, passes raw packets along and runs timers.
- **[BoltFFI](https://crates.io/crates/boltffi)** for the bridge between the core and Swift.
- **[crux-midi](https://github.com/tszarzynski/crux-midi)**, a separate crate that handles MIDI devices and connections.

The app icon, the keyboard's round button with GO:V on it, is drawn by `apple/scripts/icon.swift`. Its first lines explain how to run it again.

Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. This app isn't affiliated with or endorsed by Roland.
