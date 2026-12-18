# How some presets were made

The presets that come with the app are well-known sounds remade from the GO:KEYS's own sounds and the app's settings. Here is how six of them were built. Pick one under **Sound Presets** and open the Edit panel, the Layers Editor, the Drum Kit Editor or the Effects window to see each setting for yourself.

## Phaser Rhodes: two effects in a row

The Fender Rhodes on Air's "La Femme d'Argent" goes through a phaser and a tremolo, with plenty of chorus.

- **Sound:** Vintage EP, its cutoff lowered a little (Filter offset −5) for a darker tone.
- **Effects:** wired **Chain**, with a Tremolo on Effect 1 and a Phaser on Effect 2. The part joins at Effect 1, so it goes through the tremolo first and then the phaser.
- **Chorus and reverb:** the **Juno** chorus, the JUNO-DS's deeper one, and a reverb, each with a send of 60.

## Bass and Rhodes Split: one sound for each hand

The same song for two hands: the bass riff on the left, the Rhodes on the right.

- **Right hand, C3 and up:** the Vintage EP above, with its tremolo and phaser.
- **Left hand, up to B2:** Snug Bass, set to **Mono**, with a shorter release (−20). Its **Effect** is None and its chorus and reverb sends are 0, so it stays short and dry under the Rhodes.

To make a split of your own, see [Split the keyboard](../how-to/split.md).

## Acid Line: a 303 from one sound

The Roland TB-303 line of Phuture's "Acid Tracks" (1987): one note at a time, sliding between notes, with a squelchy filter.

- **Sound:** SC-303.
- **Play like a 303:** **Mono**, with **Legato** on and **Glide** on (time 30), so notes you play over each other slide instead of starting again.
- **Filter offset:** resonance +30 for the squelch, and the cutoff lowered (−10), which leaves room to sweep it up as you play.
- **Effect:** an Overdrive on Effect 1, and no chorus or reverb.

To sweep the cutoff with the keyboard's red pad, see [Sweep the filter with the red pad](../how-to/red-pad-filter.md).

## Hoover: a dive from the bend wheel

The "hoover" of Joey Beltram's "Mentasm" (1991) and The Prodigy's "Charly" came from the Roland Alpha Juno's "What the" patch.

- **Sound:** Hoover Again.
- **Tune:** a **Bend range** of 12, an octave, so bending down gives the dive.
- **Glide:** on (time 20), for the slides between notes.
- **Sends:** chorus 80 and reverb 50, for a wider sound.

## Wobble Bass: a filter in time with the Tempo

The dubstep wobble is a low-pass filter opened and closed by an LFO in time with the track.

- **Sound:** Saw&MG Bass1, set to **Mono**, with some resonance (+20).
- **Effect:** a Super filter on Effect 1. Its rate is set to a note value, so it sweeps in time with the **Tempo** (in Devices). Change the Tempo and the wobble follows.

## 909 Kit Rebuilt: drums rebuilt key by key

The JUNO-DS's 909 Kit plays waves the GO:KEYS doesn't have. Only its TR909 kicks and snares are there. The other keys were rebuilt in the [Drum Kit Editor](drum-kit-editor.md) the way the TR-909 made its sounds:

- **Toms:** two triangle waves a fifth apart and a little white noise, through a low-pass filter, with the pitch falling at the start.
- **Clap:** two 808 clap waves through a band-pass filter.
- **Rim:** the 808 rim with a sine on top, cut short.
- **Hi-hats:** the 808 hats layered with noise through a high-pass filter, cut short. The open hat is the TR-606's, with white noise.
- **Crash and ride:** through a high-pass filter. The 909's own cymbals were samples, so these are the closest the GO:KEYS has.
