# The P-6 over USB MIDI: what we found

What a looper that plays the GO:KEYS from a Roland P-6 relies on. Everything here was tried on a P-6 (firmware 1.02) plugged into a Mac by USB, with the GO:KEYS on Bluetooth, on 8 December 2026, with `tools/probes/p6.py`.

## Connecting

- On the Mac the ports are called **`P-6 MIDI OUT`** (what the P-6 sends) and **`P-6 MIDI IN`** (what it receives).

## What the P-6 sends while it plays (checked)

- **Clock and Start:** 976 clock ticks in 20 s at 122 bpm, 24 to the quarter note, with 0.5 ms standard deviation between ticks as the Mac received them. Start (`FA`) came with the first step's notes.
- **The granular track's sequence goes out as notes on channel 4** (G.CH): note on and a matching note off for every step, about 0.1 s apart at 122 bpm.
- **The sample pads go out as notes on channel 11** (S.CH), notes 54 and 55 here, and CC 121 (reset all controllers) on channel 11, seen once.
- **Every velocity was 100,** note offs 64. Not yet known whether that's the steps' own velocity or what the sequencer always sends.

## What the P-6 takes (checked)

- **CC 7 on channel 4 is the granular level:** at 0 the granular sound went silent while its notes still came out over USB; at 100 it came back. Whether 100 matches the level set on the panel wasn't checked.

## Playing the GO:KEYS from it (checked)

- The P-6's channel 4 notes, sent on to GO:KEYS part 1 over Bluetooth by the Mac, with the granular engine at 0, sounded **"pretty tight"** against the P-6's own pads, and no note hung.
