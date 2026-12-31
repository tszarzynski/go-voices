# Go:Voices

A Mac app for the Roland GO:KEYS. The keyboard's panel reaches only a fraction of what's inside it: over MIDI it can play about 1,408 sounds, including its JUNO-DS patches, the full GM2 set and 33 drum kits. Go:Voices lets you browse and search them all. Pick one and the keyboard switches to it over Bluetooth MIDI.

**[Download for Mac](https://github.com/tszarzynski/go-voices/releases/latest)** · **[Documentation](https://tszarzynski.github.io/go-voices/)** · **[How-to guides](https://tszarzynski.github.io/go-voices/how-to/)**

https://github.com/user-attachments/assets/0cb2b208-aa92-4bf2-af2a-8288a72e2b9a

![Go:Voices on the Mac: the 808 Kit Whole preset with Monster Bass on part 1, the sidebar of banks and tags with TB-303 open, and its 25 sounds listed by category, each with its tags beside it](docs/images/go-voices-mac.png)

## Find any sound

Browse every sound by bank and category, or by tag: the machine its waves come from (TB-303, Juno, Jupiter-8, TR-808 …) or its kind (super saw, pad, vocal …). Search looks inside sounds too, so "303" finds everything built on TB-303 waves. Right-click a sound for **More Like This**. [Browse and search →](https://tszarzynski.github.io/go-voices/guide/browse/)

## Split, layer and shape

Play up to seven sounds at once, side by side across the keyboard or layered on the same keys. Drag a lane's ends to set its keys, mute or solo parts, and set how each part plays: level, octave, mono and glide, tuning. [Arrangement →](https://tszarzynski.github.io/go-voices/guide/arrangement/) · [Edit panel →](https://tszarzynski.github.io/go-voices/guide/edit-panel/)

## Edit the sound itself

The Layers Editor opens the sound up: up to four layers, each with its own wave, pitch, filter, amp, envelopes and LFOs, plus how the layers mix and what the red pad moves. Hold **Compare** to hear where you started. [Layers Editor →](https://tszarzynski.github.io/go-voices/guide/layers-editor/)

![The Layers Editor on part 1's Monster Bass, with Compare and Reset All Layers; its four layer pads and All; the Wave, Pitch, Filter and Amp blocks with the LFOs and Step LFO, Mix and Modulation; and below, the selected wave's waveform with its gain and FXM](docs/images/go-voices-layers-editor.png)

## Build your own drum kits

The Drum Kit Editor lays the kit out like the keyboard. Hit a key and it's there to edit: up to four waves per key, envelopes, choke groups, and copy and paste between kits. Presets fill in the JUNO-DS kits the GO:KEYS can't play whole, including a rebuilt 909. [Drum Kit Editor →](https://tszarzynski.github.io/go-voices/guide/drum-kit-editor/)

![The Drum Kit Editor on part 1's 808 Kit, with Follow Keys, Compare and Reset Drum Kit; the kit's keys laid out like the keyboard, each named after its drum, with C2 selected; below, C2 · 808 Kick 2 with Copy, Paste and Reset, its four wave cards, and its Sound and Filter cards](docs/images/go-voices-drum-kit.png)

## Shape the effects

See how each part flows through three multi-effects, side by side or chained, then the chorus and reverb. 56 effect types from the JUNO-DS, with slicer steps you draw and pads that move settings as you play. [Effects →](https://tszarzynski.github.io/go-voices/guide/effects/)

![The Effects window: parts 1 and 2 flowing through Effect 1 (a Slicer, selected) and Effect 2 (an Overdrive), then the third effect (an Auto Wah), the chorus, the reverb and out; below, the Slicer's 16 steps as bars to draw, and its settings in two columns](docs/images/go-voices-effects.png)

## Loop what you play

The Looper records what you play into clips, a track for each part, and launches them in scenes. It comes with 33 backing tracks to play over, from jazz to techno. You can also control playback, and play and record patterns, from an external MIDI device (tested with the Roland P-6). [Looper →](https://tszarzynski.github.io/go-voices/guide/looper/)

## Save it as a preset

Save the whole arrangement, edits and effects included, and step through your presets like a setlist. [Presets →](https://tszarzynski.github.io/go-voices/guide/presets/)

## Built on what we found

Roland documents only a little of what the GO:KEYS accepts over MIDI. So Go:Voices was built by trying things on a real keyboard, reading values back and listening. Here's what we learned, what's confirmed and what isn't yet. [What we found about the GO:KEYS →](https://tszarzynski.github.io/go-voices/hardware/)

## Install

Download the latest version from the [Releases](https://github.com/tszarzynski/go-voices/releases) page. It runs on Macs with Apple silicon or Intel and macOS 15 or later. The iPhone and iPad versions are on hold for now. A version for another platform, such as Windows, Linux or Android, can be built on request: [open an issue](https://github.com/tszarzynski/go-voices/issues) to ask.

The app isn't notarised by Apple, so macOS blocks it the first time you open it. To open it anyway:

1. Unzip it and move **GoVoices** to Applications.
2. Open it once. macOS won't let it run.
3. In System Settings › Privacy & Security, click **Open Anyway**.

Or run this in Terminal instead:

```sh
xattr -dr com.apple.quarantine /Applications/GoVoices.app
```

Then pair the keyboard in Audio MIDI Setup: choose Window › Show MIDI Studio, then Configure Bluetooth. The app connects to it on its own. [Getting started](https://tszarzynski.github.io/go-voices/guide/getting-started/) has more.

## Building

You need a Mac with Xcode 16 or later, Rust through [rustup](https://rustup.rs), `just` and `xcodegen` (`brew install just xcodegen`), `cargo install cargo-nextest`, and `cargo install boltffi_cli@0.30.1`.

```sh
just              # format check, clippy, doc links and tests
just apple run    # build the Mac app and open it
just docs         # serve the documentation locally
```

[Building](https://tszarzynski.github.io/go-voices/guide/building/) covers every command, how the code is laid out, and CI. What the app sends to the keyboard is in [The GO:KEYS over MIDI](docs/go-keys-midi.md).

## Acknowledgements

Go:Voices builds on [GO:Plus](https://github.com/waldt/goplus) by waldt, for the list of sounds and the research into what the GO keyboards accept over MIDI, and on [GO Tone Bridge](https://github.com/madbadware/go-tone-bridge) by madbadware, for the names of the waves. It's built with [Crux](https://github.com/redbadger/crux), [crux-midi](https://github.com/tszarzynski/crux-midi) and [BoltFFI](https://crates.io/crates/boltffi). The full list, with licences and fonts, is in [Acknowledgements](https://tszarzynski.github.io/go-voices/guide/acknowledgements/).

Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. This app isn't affiliated with or endorsed by Roland.
