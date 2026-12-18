# Edit panel

The Edit panel sits beside the sound list and edits the selected part. ⌘E shows or hides it.

On the Mac it has two tabs, **Part** and **Changes**. The sound's layers and drum kits are edited in windows of their own: the [Layers Editor](layers-editor.md) and the [Drum Kit Editor](drum-kit-editor.md). The Part tab has a button to open the right one, and so does ⌘L.

Hover over a tab or a knob to see what it does to the sound, and Roland's name for it. A setting you've changed has a red ring.

## Part

![The Part tab's Level & pan, Play, Mono and Glide cards; settings left to the sound show From sound](../images/crops/part-play.png)

These settings are about how you play the part, so **they stay when you pick another sound**. Where a sound has its own value for a setting, the setting can be left at **From sound**: the part then plays each sound as it was made, and keeps doing so when you pick another one. Choose a value and the part keeps that value instead, whatever the sound. Mono, legato, glide, glide time, bend range, legato retrigger, the glide's mode, type and start, stretch tuning and analog feel all work this way.

| Card | Settings |
|---|---|
| **Level & pan** | Level and pan |
| **Play** | Velocity and octave |
| **Mono** | Mono or poly, legato, and whether legato notes retrigger |
| **Glide** | On or off, how long it takes, and when, how and from where it glides |
| **Tune** | Temperament and its key, coarse and fine tuning, bend range, **stretch tuning** (the way pianos are tuned) and **analog feel** (a slight drift, like an old synth) |
| **Filter offset** | Cutoff and resonance, raised or lowered from the sound's own |
| **Envelope offset** | Attack, decay and release, the same way |
| **Vibrato** | Its rate, depth and delay |

!!! warning "Picking another sound"
    **Kept:** everything on the Part tab, and the part's keys and its mute, solo and MIDI-only settings.

    **Reset:** your edits in the [Layers Editor](layers-editor.md) and the [Drum Kit Editor](drum-kit-editor.md). The new sound starts as the keyboard has it. [Undo](presets.md#undo) (⌘Z) brings the edits back, and [saving a preset](presets.md) keeps them.

Below them, **Layers** says whether you've changed the sound and opens the Layers Editor, and **Effects** shows the part's effect and its reverb and chorus sends, with a button to open [Effects](effects.md), where they're set.

![The Part tab's Filter offset card, with the cutoff lowered to −5, the Envelope offset and Vibrato cards, then Layers, with Open Layers Editor, and Effects, with the part's effect and sends and Open Effects](../images/crops/part-offsets.png)

For a drum kit, the Part tab shows only what works on a kit, so mono, glide, vibrato and scale tunings are hidden.

## Changes

The Changes tab lists every setting you've changed: on the part, on each layer and on a kit's keys. Each one is named in full (Layer 2 · Filter · Cutoff, Mix · Combining 1 & 2) and shows its value, with a button to put it back.

## Reset and Compare

- **Reset**, in each tab, puts a whole group back. Reset Part puts back the part's settings, Reset Layers the sound's layers, mix and modulation, and Reset Changes both.
- **Compare**, beside Reset: hold it to hear the sound as it was made, and let go to hear your changes again.
