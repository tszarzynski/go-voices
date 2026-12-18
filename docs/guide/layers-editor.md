# Layers Editor

The Layers Editor edits the sound itself.

!!! warning "Picking another sound resets layer edits"
    When you pick another sound on a part, it starts as the keyboard has it, and your layer edits are gone. [Undo](presets.md#undo) (⌘Z) brings them back, and [saving a preset](presets.md) keeps them.

    The [Part tab](edit-panel.md#part)'s settings (level, pan, octave, tuning, the filter and envelope offsets, vibrato, mono and glide) stay, and so do the part's keys and its mute, solo and MIDI-only settings.

![The Layers Editor on part 1's Monster Bass, with Compare and Reset Layers; its four layer pads and All; the Wave, Pitch, Filter and Amp blocks with the LFOs and Step LFO, Mix and Modulation; and below, the selected wave's waveform with its gain and FXM](../images/go-voices-layers-editor.png)

## Opening it

It opens in its own window, so you can keep it beside the main one while you play. Open it with any of:

- **Open Layers Editor** on the [Part tab](edit-panel.md#part). The button also says how many settings you've changed.
- ⌘L
- the Window menu

It always shows the part you're editing, named as on its lane, and has its own **Compare** and **Reset Layers** buttons. If the part plays a drum kit, you get the [Drum Kit Editor](drum-kit-editor.md) instead.

!!! note
    The app reads the sound from the keyboard before you edit it, so the keyboard needs to be connected.

## The diagram

The editor draws the sound as a diagram of how it flows, in three sections:

1. **The layers.** A pad for each of the sound's layers (Roland calls them TONE 1–4). The power icon turns a layer on or off, and the layer fades while it's off. The headphones play it on its own, even when it's off; the others fade until you click again, or until you switch a layer on or off. **All** edits every playing layer at once. A layer's menu copies, pastes (even from another sound) or resets it.
2. **The selected layer's path:** Wave → Pitch → Filter → Amp, with its LFOs and Step LFO below. An arrow runs to it from the selected layer's pad, and each block sums up what it's doing.
3. **Mix and Modulation** for the whole sound.

Click a block to show its settings underneath, grouped into cards. Right-click a block to reset it.

## Each layer

- **Wave:** step through all 1,045 waves or search them by name, and set the wave's gain and FXM (the wave modulating itself, for grit).
- **Pitch:** coarse and fine tuning, random pitch for a slightly unsteady feel, key follow, and the pitch envelope.
- **Filter:** type, cutoff, resonance, key follow (brighter up the keys), velocity (brighter the harder you play) and its curve, and the filter envelope. Each curve, from Linear to Reverse S, is drawn in its menu; Fixed ignores how hard you play.
- **Amp:** level, pan, velocity (louder the harder you play) and its curve, pan key follow, random and alternating pan, a bias that fades the layer across the keyboard, and the amp envelope, which decides whether a held note sustains or dies away.
- **Sends** (in the Amp block): how much of the layer is heard dry, and how much goes to the chorus and the reverb. The part's Chorus and Reverb sends scale them.
- **Envelopes** have every stage Roland gives them: start, attack, peak, decay, break, decay 2, sustain, release and end, plus velocity and time follow.
- **Layer start:** bring the layer in after a delay, or when you let go of the key.
- **LFO 1 and 2:** wave, rate and its detune, delay, fade in or out, key trigger, offset, and how much each one moves pitch, filter, amp and pan.
- **Step LFO:** 16 steps, played by an LFO set to the Step wave. Each step is a bar up or down from the middle: drag across them to draw a pattern.
- **Key and velocity ranges**, with fades, set by dragging. A sound can even be split inside itself.

## Mix

Mix (Roland's Tone Mix Table) shows every layer's key and velocity range as lanes over one keyboard. Here you:

- set up **velocity layers**, chosen by how hard you play, at random, or in turn;
- choose how each pair of layers combines: separately, with their filters stacked, through the **booster** (drive), or **ring-modulated** (clangy and bell-like).

## Modulation

Choose what the keyboard's red pad (CC 1) moves (vibrato, cutoff, wah, tremolo …), how far and which way, and which layers follow it. Its modulation builds up wherever you touch it. Both pads bend the pitch from their middle, as far as **Bend range** on the [Part tab](edit-panel.md#part).

![The Moves card: the red pad moves Vibrato (LFO 1) by +10, with all four layers following](../images/crops/red-pad-moves.png)

Below are the sound's other routes. For each one, choose:

- what drives it: velocity, key position, an LFO, an envelope, the silver pad, the sustain pedal …
- up to four things it moves, and by how much;
- whether each layer follows it: On, Off or Reverse.

**Add Route** starts one while the sound has one free, and **Remove** takes one away.

## Editing all layers at once

With **All** selected, a knob moves every playing layer by the same amount and a choice sets them all alike. Waves and ranges stay separate for each layer.
