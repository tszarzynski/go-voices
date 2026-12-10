# Arrangement

The arrangement runs across the top of the window. It holds up to seven parts, each playing its own sound on its own range of keys, with one lane per part.

The selected part is lit amber like the keyboard's display and drawn twice as tall, with the sound's star and an EDIT button. The other parts are silver.

![The lanes of the Femme Split preset: Snug Bass on part 2 up to B2, and Vintage EP on part 1, lit, from C3, side by side above the keyboard ruler](../images/crops/split-lanes.png)

## Keys: split and layer

Drag either end of a lane to change its range, or drag its middle to move it. Parts side by side split the keyboard; parts that overlap play together as a layer.

## Select, mute and solo

- **Select** a part with ⌘1 to ⌘7, or by clicking its lane.
- **Mute** a part with the speaker on its lane (⌥⌘1 to ⌥⌘7).
- **Solo** a part with the headphones on its lane, when there's more than one part. The others fade until you click again. A muted part plays while it's soloed, and is muted again when the solo ends. Solo silences parts played from MIDI too.
- **Play a part from MIDI only** with the plug on its lane. The keys stop playing it, and only MIDI on its channel does (part 2 on channel 2), so Live can play a beat on one part while you play the others. While a track is armed in the Looper, the keys play only its part, MIDI-only or not, so you hear and record it on its own; disarm it and every part plays as its plug says. The keys always play at least one part. Each part uses its own share of the keyboard's voices, so many layered parts can run out of notes on big chords.

## Pick and edit

Click a lane, then pick sounds from the list for that part. Double-click a lane to open it in the [Edit panel](edit-panel.md).

## Add and remove parts

- **Add Part**, under the lanes, adds a part across the whole keyboard, layered over the others.
- **Remove**, in a lane's right-click menu, gives its keys to a neighbour. Its Looper track and loops go with it, and the parts after it take their tracks down with them.
- **Duplicate**, in the same menu, adds a copy of the part after the others: its sound, settings, layer and drum edits and keys, so it plays over the same keys. A copy of a MIDI-only part is MIDI only too, on its own channel. Change the copy's sound or settings to layer the part with a variation of itself.
- **Copy Settings to**, in the same menu, copies this part's [Part tab](edit-panel.md#part) settings to another part. Its sound, layers and keys stay behind.
- **Back to One Sound**, in the preset's menu, keeps only the selected part.
