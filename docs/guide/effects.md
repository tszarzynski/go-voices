# Effects

The **Effects** button, beside the Devices button, opens a window that shows how each part's sound flows: through Effect 1, Effect 2 or neither, then through Effect 3, the chorus and the reverb.

![The Effects window, wired Split: parts 1 and 2 flowing through Effect 1 (a Slicer, selected) and Effect 2 (an Overdrive), then Effect 3 (off, set on the keyboard), the chorus, the reverb and out; below, the Slicer's 16 steps as bars to draw, and its settings in two columns](../images/go-voices-effects.png)

## Split or Chain

- **Split:** Effect 1 and Effect 2 sit side by side and both feed Effect 3. This is how the keyboard itself is wired.
- **Chain:** all three run one after another, and each part joins at the effect it's set to. Effect 1 goes through all three, Effect 2 through the last two.

## Effect types

There are 56 effect types from the JUNO-DS, in groups: filters, tone and dynamics, modulation, drive and amps, lo-fi, delays and reverb, and pitch. Their settings are laid out in cards. Step effects (slicer, step filter, step pan, step ring mod, step pitch shifter) have bars you draw. The step pitch shifter's bars go up or down from the note, a semitone at a time.

## Controls

Each effect can have up to four controls. A control lets the red pad, bend (either pad) or the sustain pedal move one of the effect's settings as you play, like a rotary's speed or a delay's feedback.

Bend works in both directions. Set a part's bend range to 0 and bend moves only the effect.

## Sends

Each part picks its effect and sets its sends, and each effect has its own sends to the chorus and reverb.

A part's sends scale what its sound's layers send, so turning up a part's Chorus also opens up layers that send none.

## How many sounds keep their own effect

Many sounds come with an effect of their own, such as an organ's rotary or an electric piano's tremolo. Only two can keep it at a time, because a part can pick only Effect 1 or Effect 2. Set either to **From sound** and it plays the effect of the first part sent to it.

Any other part sent to that effect plays through the same one, which suits it only if it's a similar sound. A part set to **None** plays without one. However many parts you play, only two sounds keep their own effect, so give Effects 1 and 2 to the sounds that need them most.

Effect 3 comes after the other two, on every part. The chorus and reverb have no such limit: every part sends to them, each in its own amount, though all parts share one type of each.

## Reset and copy

Right-click a block for its menu. A picked effect also has **Reset** at the right of its Type row.

- **Reset** puts the settings of Effect 1, 2 or 3, the chorus or the reverb back to its type's own: an effect's settings, controls and sends, or the chorus's or reverb's level and settings. Its type stays, and so does whether the chorus or reverb is on. To reset one setting, right-click its knob instead.
- **Copy to**, on Effect 1, 2 or 3, gives another effect the same type and every setting. An effect left to the sound (**From sound**) or off has nothing to copy.

**Reset Effects**, beside Split or Chain, puts everything back as the keyboard has it, types included: every effect, the chorus, the reverb and the wiring. Each part's choice of effect and its sends are the part's own settings, so they stay: **Reset Part** puts them back.

## Reverb and chorus

The reverb and chorus are shared by every part. Click their blocks to turn them on or off and to set their level and type.

- **Reverb:** halls, rooms and stages, plus **Delay** and **Pan Delay** echoes.
- **Chorus:** **GM2**, the keyboard's gentle one, or **Juno**, the JUNO-DS's deeper one.

## On the keyboard

Effect 3 is the keyboard's own: its **Func + red pads** switch it on and off and change one of its settings. The app doesn't see those changes, and Effect 3's block says so.
