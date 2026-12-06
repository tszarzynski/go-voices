# Go:Voices

Browse, search and pick any of the ~1,414 sounds a Roland GO:KEYS can play over MIDI (its JUNO-DS patches, the GM2 set and 33 drum kits), and send the pick to the keyboard over Bluetooth MIDI. Runs on the Mac (iPhone and iPad are parked for now).

![Go:Voices on the Mac: the preset 808 Kit Whole, edited, with Save and the Effects and keyboard buttons; part 1, Monster Bass, a synth bass on every key, lit amber with its star, mute and EDIT; the tree of banks and tags, TB-303 open; and its 25 sounds by category, each with its tags (Juno · Saw, Square) beside its address](docs/images/go-voices-mac.png)

The sound list comes from [GO:Plus](https://github.com/waldt/goplus)'s `GO-sounds.md` (see [Acknowledgements](#acknowledgements)). Selecting a sound sends bank select (CC 0 / CC 32) and a program change on the chosen channel (default 1).

## Download (Mac)

Test builds are on the [Releases](https://github.com/tszarzynski/go-voices/releases) page, one for each tagged version. They run on Apple silicon and Intel Macs with macOS 15 or later.

They aren't notarised by Apple, so macOS blocks the app the first time. Unzip it, move **GoVoices** to Applications and open it once, then in System Settings › Privacy & Security choose **Open Anyway**. Or, in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/GoVoices.app
```

## What it does

### Browse and search

Find sounds by bank and category, with favourites and recents. On the Mac, ↑ and ↓ (or ⌘← and ⌘→) step through the list.

- **Tags:** every sound's waves were read from the keyboard, and tagged by the machine they come from (TB-303, Juno, Jupiter-8, SH-101 & SH-2, Moog, Oberheim, Prophet-5, D-50, JD-800, TR-808 & 909) or their kind (super saw, saw, square, sine, triangle, noise, pad, vocal). The tree lists each tag's sounds, and each sound shows its first tags.
- **Search** matches names and categories first, then the waves a sound plays and its tags: "303" finds every sound built on TB-303 waves, whatever it's called.
- **More Like This** (right-click a sound) lists the sounds built on the same waves, the most alike first.
- **Silent sounds:** six JUNO-DS sounds (87·72·059–064) play only waves the GO:KEYS hasn't got; they're dimmed and marked.

### Arrangement

The centre of the app, across the top: up to four parts, each a whole sound on its own keys, one numbered lane each.

- **The selected part** is lit amber like the keyboard's display, twice as tall, with its sound's star and EDIT; the others are silver pads.
- **Keys:** drag either end of a lane to set its keys, or its middle to move it. Side by side the parts split the keyboard; overlapping, they layer.
- **Mute:** a speaker on each lane (⌥⌘1 to ⌥⌘4 on the Mac). ⌘1 to ⌘4 select a part.
- **Solo:** headphones on each lane, with more than one part, to hear only that part; the others fade until you click again.
- **Pick and edit:** tap a lane to pick sounds for that part; double-tap it to edit it.
- **Add part**, under the lanes, adds a part on every key, over the others. **Remove**, in a lane's menu (right-click), gives its keys to a neighbour.
- **Copy Settings to**, in the same menu, gives another part this one's Part-tab settings (not its sound, layers or keys). **Back to One Sound**, in the preset's menu, keeps only the selected part.

### Edit panel

Beside the list, for the selected part (⌘E opens or closes it). On the Mac it has two tabs, Part and Changed; the sound's layers, or a drum kit, are edited in a window of their own (below). Hover a tab or a knob to see what it changes.

#### Part

How you play this part, kept when you pick another sound. Where the sound has its own setting, it starts as **Sound's**: the sound plays as it's made until you set it.

- **Mix:** level, pan
- **Play:** octave, velocity
- **Mono:** mono/poly, legato and its retrigger
- **Glide:** on or off, its time, and when, by what and from where it glides
- **Tune:** temperament and key, coarse, fine, bend range, **stretch tuning** (as a piano is tuned) and **analog feel** (slight drift, as an old synth's)
- **Offsets** on the sound's filter, envelope and vibrato
- **Effect sends**

#### Layers Editor

Edits the sound itself; it's reset when you pick another sound (keep edits in a preset). A window beside the main one, to keep open while you play: the Part tab's **Open Layers Editor** opens it (it says how many settings are changed), as does ⌘L or the Window menu. It follows the part being edited, named as on its lane, with **Compare** and **Reset All Layers** of its own; for a part playing a drum kit, it's the Drum Kit Editor instead. The app reads the sound from the keyboard first, so it needs one connected.

![The Layers Editor on part 1's Monster Bass, named as on its lane, with Compare and Reset All Layers; its four layer pads (Juno Saw HD lit, two TB Dst Saw A, Sync Sweep) and All; the wave, pitch, filter and amp blocks, the LFOs and step LFO, mix and modulation; beneath, the lit wave's waveform and its gain and FXM](docs/images/go-voices-layers-editor.png)

A **diagram of how the sound flows**, in three sections joined by arrows:

1. **A pad for each layer** (Roland's TONE 1–4): its **power** icon turns it on or off, its **headphones** play it alone, and **All** edits every playing layer at once. A layer's menu copies, pastes (even from another sound) or resets it.
2. **The layer's blocks**, Wave → Pitch → Filter → Amp, with its **LFOs** and **Step LFO** beneath, each summing up what it does.
3. **The whole sound's Mix and Modulation.**

Click a block to show its settings below, in cards by what they do; right-click it to reset it.

- **Wave:** step through the 1,045 waves or search them by name; its **gain** and **FXM** (the wave modulating itself, for grit).
- **Pitch:** coarse, fine, random pitch for a slightly-out feel, key follow, and the **pitch envelope**.
- **Filter:** type, cutoff, resonance, key follow, velocity and its curve (each curve drawn in its menu), and the **filter envelope**.
- **Amp:** level, pan, velocity and its curve, pan follow, random and alternate pan, a bias that fades it across the keys, and the **amp envelope** (whether a held note sustains or dies away). Its **sends**: how much of the layer is heard dry, and how much goes to the chorus and the reverb (a part's Chorus and Reverb scale them).
- **Envelopes** are Roland's whole: start, attack, peak, decay, break, decay 2, sustain, release, end, with velocity and time follow.
- **Layer start:** come in after a delay, or on release.
- **LFO 1 and 2:** wave, rate and its detune, delay, fade in or out, key trigger, offset, and how far each moves pitch, filter, amp and pan.
- **Step LFO:** 16 steps drawn as bars, played by an LFO whose wave is Step.
- **Key and velocity ranges,** with fades, set by dragging (a sound can be split inside itself).
- **Mix** (Roland's Tone Mix Table): every layer's keys and velocities as lanes over one keyboard; **velocity layers** (picked by velocity, at random or in turn); and how each pair of layers combines: apart, stacked filters, through the **booster** (drive) or **ring-modulated** (clangy, bell-like).
- **Modulation:** what the keyboard's **red pad** (CC 1) moves (vibrato, cutoff, wah, tremolo …), how far, and which layers follow it. The sound's **other routes** are edited beneath it: what drives each (velocity, key position, an LFO, an envelope, the silver pad, the sustain pedal …), up to four things it moves, how far, and each layer On, Off or Reverse; add one while a route is free.

**All layers** edits every playing layer at once: a knob moves each by the same amount, a choice sets each alike; the wave and the ranges stay each layer's own.

#### Drum Kit Editor

For a part playing a drum kit, the Part tab's **Open Drum Kit Editor** (or ⌘L) opens the Drum Kit Editor instead, beside the main one.

![The Drum Kit Editor on part 1's 808 Kit, named as on its lane, with Follow Keys, Compare and Reset Drum Kit, over the kit's keys laid out as the keyboard's, each drum's name written down its key and the hi-hats marked with choke group 1, C2 lit; beneath, C2 · 808 Kick 2 with Copy, Paste and Reset, and its four waves as cards (Wave 1 the TR808 Kick, edited, the rest off), each with its level, coarse, fine, pan and softest and hardest hits, then its Sound and Filter cards](docs/images/go-voices-drum-kit.png)

- **The kit's keys across the top**, laid out as the keyboard's, each with its drum written down it; scroll them with the mouse wheel. A key hit on the keyboard is shown (**Follow Keys** off keeps the key shown while you play). A number on a key is its **choke group**.
- **Each key's four waves**, as cards: on or off, step through the waves or choose one by name, level, tune and pan; with **Waves by velocity** on, the softest and hardest hit each plays at. Waves the GO:KEYS hasn't are named as missing.
- **Each key's settings**, two cards to a row: Sound (level, pitch, pan), Filter, the **amp, filter and pitch envelopes** (drawn), Hits (**choke group**, naming the keys that cut each other off; hit again, one-shot, held), Random (pitch and pan) and Sends.
- **Copy and paste** a key whole, in a kit or into another; **Reset** a key or the whole kit; **Compare** hears the kit as made.
- The Part tab keeps only what works on a kit (no mono, glide, vibrato or scale tunings).

**Kits:** the JUNO-DS's 19 preset kits and five of its DS kits, in their own bank, and GM2's nine. Presets give the gapped ones (whose waves the GO:KEYS lacks) whole: **808 Kit Whole**, **909 Kit Rebuilt** (its toms, clap, rim and hats built as the 909 made them), **808 Kit Long** (the 808 drums, with a long 808 bass on C4 to C6), **Lo-fi Kit**, **EDM Kit 1 Whole** and **Drum&Bs Kit Whole**.

#### Changed

Every setting you've changed, of the part, of each layer and of a kit's keys, named in full (Layer 2 · Filter · Cutoff, Mix · Combining 1 & 2), with its value and a button to put it back.

- **Reset** in each tab: Reset Part, Reset All Layers, Reset All.
- **Compare**, beside Reset: hold it to hear the part's sound as it was made; let go to hear your changes again.

### Effects

**Effects**, beside the keyboard button, opens a window of how each part's sound flows: through Effect 1, Effect 2 or none, then the Keyboard effect, the chorus and the reverb.

![The Effects window: parts 1 and 2 flowing through Effect 1 (a Slicer, lit) and Effect 2 (an Overdrive), then the Keyboard effect (an Auto wah), the chorus, the reverb and out; beneath, Effect 1's type in one line, its 16 steps as bars to draw with what they do beside them, and its Slicer, Trigger and Output settings in two columns](docs/images/go-voices-effects.png)

- **Split or Chain**: Effect 1 and 2 side by side, then the Keyboard effect (the keyboard's own wiring); or all three one after another, a part joining at the effect it's set to (Effect 1 goes through all three, Effect 2 the last two).
- **47 effect types** from the JUNO-DS, in groups: filters, tone and dynamics, modulation, drive and amps, delays and reverb, pitch. Their settings sit in cards; a slicer's, step filter's or step pan's steps are bars to draw.
- **Controls**: up to four per effect, the red pad, bend (either pad) or the sustain pedal moving one of its settings while you play (a rotary's speed, a delay's feedback …). Bend works both ways; with a part's Bend range at 0 it moves only the effect.
- **Each part** picks its effect and its sends; **each effect** has its own sends to the chorus and reverb too. A part's sends scale what its sound's layers send; turning a part's Chorus up opens the layers that send none.
- **Reverb and chorus**, shared by every part: click their blocks to switch them on or off and set their level and type (the reverb's halls, rooms, stages, or **Delay** and **Pan delay** echoes; **GM2**, the keyboard's gentle chorus, or **Juno**, the JUNO-DS's deeper one).
- The keyboard's **Func + red pads** share the Keyboard effect (Help says how).

### Presets

Save the arrangement and bring it back in one tap, from Presets in the tree (each with a small map of its parts), stepped through like a setlist.

- **New** (⌘N) starts again from one part playing 88StageGrand, with the keyboard's own settings; **New with This Sound**, in a sound's menu, starts one with that sound.
- **Revert to Saved** throws a preset's changes away. Before unsaved changes are replaced, the app asks whether to save them.
- Presets keep the parts, their sounds, keys, edits and effects.

### Also

- **Held notes keep their sound** when you pick a new one (the keyboard's own Patch Remain, which the app switches on).
- **Everything is kept** between launches and sent again when the keyboard connects.
- **Tempo**, in the keyboard sheet: synced LFO rates and layer delays follow it.
- **Keys**, in the keyboard sheet: velocity (Real or Fixed), its curve, master tune and transpose, read from the keyboard and changed there too; they're the keyboard's own, not kept in presets.
- **Text size** (View › Text Size: Comfortable or Compact, ⌘− and ⌘+) and **theme** (View › Theme: Red, the keyboard's body, or Dark).
- **Help and About**, in the Help and app menus (⌘?).

What the app writes to the keyboard, and what we found by trying it, is in [docs/go-keys-midi.md](docs/go-keys-midi.md).

## Layout

| Path | What |
|---|---|
| `catalogue/` | The sounds (`data/patches.tsv`, the drum kits read from the keyboard in `data/kits.tsv`, and each sound's waves in `data/sound-waves.tsv`), categories, banks, tags, search. `no_std`. |
| `shared/` | The Crux core: the tree of places, search, selection, favourites and recents, the parts and their keys, the Edit panel's settings and their SysEx, saved settings, the view model. |
| `shared_ffi/` | BoltFFI bridge and Swift type generator. |
| `apple/` | SwiftUI app for macOS 15 (XcodeGen). iPhone and iPad are parked: their code stays, unbuilt. |
| `tools/import-sounds/` | Rebuilds `patches.tsv` from `GO-sounds.md`. |
| `tools/probes/sounds.py` | Reads every sound's layers and waves from a connected keyboard (about 13 minutes) into `sound-index.json`; `tools/catalogue/sound_waves.py` turns that into `sound-waves.tsv`. |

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
