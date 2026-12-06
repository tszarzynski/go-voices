# Go:Voices

A Mac app for the Roland GO:KEYS. The keyboard's panel reaches only a fraction of what's inside it: over MIDI it can play about 1,414 sounds, including its JUNO-DS patches, the full GM2 set and 33 drum kits. Go:Voices lets you browse and search them all. Pick one and the keyboard switches to it over Bluetooth MIDI.

**[Read the documentation](https://tszarzynski.github.io/go-voices/)** · **[Download for Mac](https://github.com/tszarzynski/go-voices/releases/latest)**

![Go:Voices on the Mac: the 808 Kit Whole preset with Monster Bass on part 1, the sidebar of banks and tags with TB-303 open, and its 25 sounds listed by category, each with its tags beside it](docs/images/go-voices-mac.png)

## What you can do

- **[Browse and search](https://tszarzynski.github.io/go-voices/guide/browse/)** every sound by bank, category or tag (TB-303, Juno, super saw …), and find sounds built from the same waves.
- **[Arrange](https://tszarzynski.github.io/go-voices/guide/arrangement/)** up to four sounds at once, split across the keyboard or layered on the same keys.
- **[Shape how each part plays](https://tszarzynski.github.io/go-voices/guide/edit-panel/)**: level, octave, mono and glide, tuning, and offsets to the sound.
- **[Edit the sound itself](https://tszarzynski.github.io/go-voices/guide/layers-editor/)** in the Layers Editor, down to each layer's wave, filter, envelopes and LFOs.
- **[Edit drum kits](https://tszarzynski.github.io/go-voices/guide/drum-kit-editor/)** key by key in the Drum Kit Editor.
- **[Set up the effects](https://tszarzynski.github.io/go-voices/guide/effects/)**: two multi-effects and the Keyboard effect, split or chained, plus chorus and reverb.
- **[Save presets](https://tszarzynski.github.io/go-voices/guide/presets/)** and step through them like a setlist.

## Install

Download the latest version from the [Releases](https://github.com/tszarzynski/go-voices/releases) page. It runs on Macs with Apple silicon or Intel and macOS 15 or later. The iPhone and iPad versions are on hold for now.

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
just              # format check, clippy and tests
just apple run    # build the Mac app and open it
just docs         # serve the documentation locally
```

[Building](https://tszarzynski.github.io/go-voices/guide/building/) covers every command, how the code is laid out, and CI. What the app sends to the keyboard is in [The GO:KEYS over MIDI](docs/go-keys-midi.md).

## Acknowledgements

Go:Voices builds on [GO:Plus](https://github.com/waldt/goplus) by waldt, for the list of sounds and the research into what the GO keyboards accept over MIDI, and on [GO Tone Bridge](https://github.com/madbadware/go-tone-bridge) by madbadware, for the names of the waves. It's built with [Crux](https://github.com/redbadger/crux), [crux-midi](https://github.com/tszarzynski/crux-midi) and [BoltFFI](https://crates.io/crates/boltffi). The full list, with licences and fonts, is in [Acknowledgements](https://tszarzynski.github.io/go-voices/guide/acknowledgements/).

Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. This app isn't affiliated with or endorsed by Roland.
