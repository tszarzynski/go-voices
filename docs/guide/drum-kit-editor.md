# Drum Kit Editor

When the part plays a drum kit, **Open Drum Kit Editor** on the [Part tab](edit-panel.md#part) (or ⌘L) opens the Drum Kit Editor in its own window. Like the [Layers Editor](layers-editor.md), it follows the part you're editing and needs the keyboard connected.

!!! warning "Picking another sound resets drum edits"
    When you pick another sound on a part, it starts as the keyboard has it, and your drum edits are gone. [Undo](presets.md#undo) (⌘Z) brings them back, and [saving a preset](presets.md) keeps them.

    The [Part tab](edit-panel.md#part)'s settings (level, pan, octave, tuning, the filter and envelope offsets, vibrato, mono and glide) stay, and so do the part's keys and its mute, solo and MIDI-only settings.

![The Drum Kit Editor on part 1's 808 Kit, with Follow Keys, Compare and Reset Drum Kit; the kit's keys laid out like the keyboard, each named after its drum, with C2 selected; below, C2 · 808 Kick 2 with Copy, Paste and Reset, its four wave cards, and its Sound and Filter cards](../images/go-voices-drum-kit.png)

## Keys

The kit's keys run across the top, laid out like the keyboard, with each drum's name written along its key. Scroll them with the mouse wheel.

When you hit a key on the keyboard, the editor jumps to it. Turn **Follow Keys** off to stay on the key you're editing while you play.

A number on a key is its choke group.

## Waves

Each key plays up to four waves, shown as cards. For each one you can:

- turn it on or off;
- step through the waves or pick one by name;
- set its level, tuning and pan;
- with **Waves by velocity** on, set the softest and hardest hit it plays at.

Waves the GO:KEYS doesn't have are marked as missing.

## Key settings

Two cards to a row:

- **Sound:** level, pitch and pan
- **Filter**
- **Amp, filter and pitch envelopes**, each drawn as a graph
- **Hits:** the key's **choke group** (and the keys that cut each other off), what a second hit does while the first still rings, one-shot, and whether a held key sustains
- **Random:** pitch and pan
- **Sends**

## Copy, reset and compare

- **Copy and paste** a whole key (its waves, envelopes and name), within a kit or into another one. Right-click a key for the same.
- **Reset** a key or the whole kit.
- Hold **Compare** to hear the kit as it was made.

## The kits

The JUNO-DS's 19 preset kits and five of its DS kits are in their own bank, plus GM2's nine.

Some kits have gaps, because the GO:KEYS lacks some of their waves. Presets fill those gaps:

- **808 Kit Whole**
- **909 Kit Rebuilt**, with its toms, clap, rim and hi-hats rebuilt the way the 909 made them
- **808 Kit Long**, the 808 drums with a long 808 bass from C4 to C6
- **Lo-fi Kit**, darker and shorter, through Lo-fi compress
- **EDM Kit 1 Whole**
- **Drum&Bs Kit Whole**
