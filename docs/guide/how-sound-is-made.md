# How the sound is made

When you play a key, the GO:KEYS passes the note through several stages before you hear it. This page follows a note from the key to the speakers and says, at each stage, what can keep it silent.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "sound-path.svg"
</div>

## Parts

The [arrangement](arrangement.md) holds up to seven parts, each with its own sound on its own range of keys. A key plays every part whose keys include it, and each part checks the key on its own.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "which-parts.svg"
</div>

A part plays only the keys of its lane, so parts side by side split the keyboard and parts that overlap play together. A muted part is silent. While a part is soloed, only that part is heard, even if it's muted. The plug on a lane (**MIDI only**) takes the part off the keys, and then only MIDI on its channel plays it. The keys always play at least one part: with none left on them, the keyboard plays part 1 anyway.

Each part's **Level**, on the [Part tab](edit-panel.md#part), scales everything it plays. Each part also uses its own share of the keyboard's voices, so many layered parts can run out of notes on big chords.

## Layers

A part plays one sound, and a sound has up to four layers (Roland calls them TONE 1–4). Each layer has its own wave and settings, and you hear the layers that play mixed together.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "layers.svg"
</div>

A layer plays a note when:

- it's **on** (the power icon on its pad);
- the note is within its keys, **Lowest** to **Highest**;
- **Velocity layers** is On and the note is within its velocities, **Softest** to **Hardest**. With Velocity layers Off, every layer plays at any velocity, whatever its range; with Random or Cycle, one layer plays each note.

The fades soften a range's edges, so one layer can blend into another. The headphones on a layer's pad play it on its own, to hear what it adds. See [Mix](layers-editor.md#mix) in the Layers Editor.

## Inside a layer

Each layer runs the same way, left to right: its wave, then pitch, filter and amp. Each of the last three has an envelope that shapes it over the note.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "inside-layer.svg"
</div>

- **Wave:** the recording the layer starts from, with its **Gain**. A few JUNO-DS sounds use waves the GO:KEYS doesn't have, and those layers are silent.
- **Pitch:** **Coarse** and **Fine** tuning. The pitch envelope bends the pitch over the note, as far as its **Depth**; at 0 it doesn't move.
- **Filter:** **Type**, **Cutoff** and **Resonance**. With the type Off, the filter's settings do nothing.
- **Amp:** **Level** and **Pan**. The amp envelope makes a note start, hold and fade: with **Sustain** at 0, notes die away while you hold them. **Delayed start** near its top is longer than most notes, so short notes stay silent.
- **Sends:** each layer has its own **Dry**, **Chorus** and **Reverb** sends.

See [Each layer](layers-editor.md#each-layer) in the Layers Editor.

## What moves a layer

The LFOs, the red pad and the sound's other routes move a layer's settings while you play. Each moves a setting by its own depth or amount: at 0, nothing moves.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "modulation.svg"
</div>

- **LFO 1 and LFO 2** each repeat a wave at their **Rate**, and move the pitch, filter, amp or pan as far as the depths in their **Moves** card.
- The **Step LFO** is 16 steps you draw. An LFO plays them when its **Wave** is **Step**, and they move as far as that LFO's depths.
- The **red pad** moves the sound's **Target 1–4**, each by its **Amount**. It builds up while you hold it, wherever you touch, and falls back within half a second.
- The sound's **other routes** each take a source, such as velocity or a controller, to up to four targets. Each layer follows a route **On**, the other way round (**Reverse**), or not at all (**Off**). The GO:KEYS keys don't send aftertouch, so a route from aftertouch does nothing.

See [Modulation](layers-editor.md#modulation) in the Layers Editor.

## Drum kits

A part can play a drum kit instead of a sound. A kit has no layers: each key has its own sound, made of up to four waves, picked by how hard you play (**Waves by velocity**). Some keys of JUNO-DS kits use waves the GO:KEYS doesn't have; the [Drum Kit Editor](drum-kit-editor.md) marks them, and they're silent.

## Effects

After its layers, each part's sound goes through the effects. Each part picks **Effect 1**, **Effect 2** or **None** in the [Effects](effects.md) window; how the effects are wired decides where it goes from there.

**Split**, the keyboard's own wiring: Effect 1 and Effect 2 side by side, both into Effect 3.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "effects-split.svg"
</div>

**Chain:** all three in a row. A part joins at the effect it's set to, so a part on Effect 2 skips Effect 1.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "effects-chain.svg"
</div>

- **From sound:** Effect 1 or 2 set to From sound plays the effect that comes with the first part set to it.
- **Effect 3** is on every part. The keyboard's Func button with the red pads switches it on and off without telling the app.
- **Chorus and reverb** are shared by every part, and each can be switched off. A part's sends scale what its layers send. Many sounds' layers send nothing to the chorus, so when you turn the part's Chorus up, the app sets their chorus sends to full, unless you've set one yourself in the Layers Editor. A layer with its chorus send at 0 adds no chorus, however high the part's send.

See [Effects](effects.md).

## No sound?

Check these in order, following the note:

1. Is the part's lane over the key you play?
2. Is the part muted, is another part soloed, or is the part's plug (MIDI only) on?
3. Is the part's level above 0?
4. Is at least one layer on? With Velocity layers On, is your playing within a layer's Softest to Hardest, and the key within its Lowest to Highest?
5. In the layer, check its Level, the amp envelope's Sustain and Delayed start.
6. Does the GO:KEYS have the layer's wave? Layers on missing waves are silent.
7. If something should move but doesn't: is its depth or amount above 0, and is the layer's route On?
8. If an effect isn't heard: is it switched on? Effect 3 can be switched off on the keyboard itself, and a chorus needs the layers to send some.

[What we found about the GO:KEYS](../hardware.md) has more of how the keyboard behaves.
