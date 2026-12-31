# Arrangement

The arrangement runs across the top of the window. It holds up to seven parts, each playing its own sound on its own range of keys, with one lane per part.

The selected part is lit amber like the keyboard's display and drawn twice as tall, with an EDIT button that opens the [Edit panel](edit-panel.md). The other parts are silver. A lane's keys read **Oct +1** (or −1, and so on) when its octave is shifted.

![The lanes of the Femme Split preset: Snug Bass on part 2 up to B2, and Vintage EP on part 1, lit, from C3, side by side above the keyboard ruler](../images/crops/split-lanes.png)

## Keys: split and layer

Drag either end of a lane to change its range, or drag its middle to move it. Parts side by side split the keyboard; parts that overlap play together as a layer.

## Select, mute and solo

- **Select** a part with ⌘1 to ⌘7, or by clicking its lane.
- **Mute** a part with the speaker on its lane (⌥⌘1 to ⌥⌘7). A muted lane fades.
- **Solo** a part with the headphones on its lane, when there's more than one part. The others fade until you click it again, or another part's. A muted part plays while it's soloed, and is muted again when the solo ends. Solo silences parts played from MIDI too, and lasts until the app quits.
- **Play a part from MIDI only** with the plug on its lane. The keys stop playing it, and only MIDI on its channel does (part 2 on channel 2), so Live can play a beat on one part while you play the others. The keys always play at least one part. While a track is armed in the [Looper](looper.md), the keys play only its part, MIDI-only or not. Each part uses its own share of the keyboard's voices, so many layered parts can run out of notes on big chords.

## Pick and edit

Click a lane, then pick sounds from the list for that part. Double-click a lane to open it in the [Edit panel](edit-panel.md).

## Add and remove parts

- **Add Part**, under the lanes, adds a part across the whole keyboard, layered over the others. It starts fresh, playing 88StageGrand with the keyboard's own settings. To layer a copy of a part instead, use **Duplicate**.
- **Remove**, in a lane's right-click menu, gives its keys to a neighbour. The parts after it move up a place and keep their settings, their effect and reverb send included. The part's Looper track and its loops go with it.
- **Duplicate**, in the same menu, adds a copy of the part after the others: its sound, settings, layer and drum edits and keys, so it plays over the same keys. A copy of a MIDI-only part is MIDI only too, on its own channel. Change the copy's sound or settings to layer the part with a variation of itself.
- **Copy Settings to**, in the same menu, copies this part's [Part tab](edit-panel.md#part) settings to another part. Its sound, layers and keys stay behind.

A part the app no longer plays (after Remove, or when you recall a preset with fewer parts) is silenced on the keyboard, so MIDI on its channel plays nothing.
