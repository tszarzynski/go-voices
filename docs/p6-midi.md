# The P-6 over USB MIDI: what we found

What a looper that plays the GO:KEYS from a Roland P-6 relies on. Everything here was tried on a P-6 (firmware 1.02) plugged into a Mac by USB, with the GO:KEYS on Bluetooth, on 8 December 2026, with `tools/probes/p6.py`.

## Connecting

- On the Mac the ports are called **`P-6 MIDI OUT`** (what the P-6 sends) and **`P-6 MIDI IN`** (what it receives).

## What the P-6 sends while it plays (checked)

- **Clock and Start:** 976 clock ticks in 20 s at 122 bpm, 24 to the quarter note, with 0.5 ms standard deviation between ticks as the Mac received them. Start (`FA`) came with the first step's notes.
- **The granular track's sequence goes out as notes on channel 4** (G.CH): note on and a matching note off for every step, about 0.1 s apart at 122 bpm.
- **The sample pads go out as notes on channel 11** (S.CH), notes 54 and 55 here, and CC 121 (reset all controllers) on channel 11, seen once.
- **Each step's own velocity goes out** (checked again: 65, 80, 100 and 110 from steps set apart); note offs are velocity 64 from the sequencer, 0 from a pad pressed by hand.

- **The pads' notes: six to a bank, on channel 11,** pad 1 to 6: bank A 48–53, B 54–59, C 60–65 (so, by the same step, H 90–95), all velocity 100.
- **The granular level, moved by hand, goes out as CC 7 on channel 4,** 0 to 100 (197 messages for a slow sweep down and up).
- **Recorded knob motion goes out as CC 76,** on channel 4 and on the Auto channel (15) both: 13 and 21 values in 15 s, 82–114. Nothing else did. On the GO:KEYS CC 76 is another setting (GM2's vibrato rate), so the looper records and passes on only notes.
- **CTRL 1–3 send nothing in normal playing mode** (turned one by one, stopped: only clock came out). Roland's control change list has only granular and delay/reverb settings (CC 76 is Granular Coarse Tune, CC 74 Filter Cutoff, CC 89–92 delay and reverb), no switch for sending them, and no CTRL knobs. Using the P-6's knobs to control the GO:KEYS was dropped, 8 December 2026.
- **Clock goes out while stopped too;** Start and Stop with PLAY and STOP.
- **Keyboard mode's pads go out as notes on channel 4** (the granular channel), as the sequencer's do: 16 notes played by hand (60–71), all velocity 100, each with its note off (velocity 64). So the looper records Keyboard mode as it is (8 December 2026).
- **A pad turned down to level 0 still sends its note** (channel 11, velocity 100, with its note off), like a pad that sounds. The P-6 has no sample level over MIDI (Roland's control change list has none), so the looper can't silence pads itself. Using pads for looper control or as a drum machine was dropped, 8 December 2026: a GO:KEYS drum kit on a part, played from Keyboard mode, does the drum machine already.

## What the P-6 takes (checked)

- **CC 7 on channel 4 is the granular level:** at 0 the granular sound went silent while its notes still came out over USB; at 100 it came back. Whether 100 matches the level set on the panel wasn't checked.

## Playing the GO:KEYS from it (checked)

- The P-6's channel 4 notes, sent on to GO:KEYS part 1 over Bluetooth by the Mac, with the granular engine at 0, sounded **"pretty tight"** against the P-6's own pads, and no note hung.

## The looper on the Mac (heard)

The `looper` crate, driven by `tools/loop-test` on the Mac (P-6 on USB in, GO:KEYS on Bluetooth out), on 8 December 2026 (`loop-test` removed 11 Dec 2026, once the Mac app's Looper covered it; it's in git at `e70f62c`, its last state before removal at `7eb2471`):

- A 1-bar loop recorded from the granular track and played on part 1 sounded good, "maybe a tiny bit behind" the P-6's pads; **sending loop notes 10 ms early** improved it. That's the starting Bluetooth delay.
- Two and more parts looped together, in time; a 2-bar loop played both bars and stayed lined up.
- Stop and Start: the loops stopped at once and came back in on the first beat, no hanging notes.
- Mute, unmute and clear did what they should, no hanging notes.
- Once, a recording didn't take; the next try did. Not known whether it was a key slip.
- The P-6 sends clock while stopped too (the tempo showed before PLAY).

## The looper in the core (heard)

The same 1-bar test through the Crux core, with `tools/loop-test` as a shell that stamps what arrives and sends timed messages at their time (as the Android app will), the core running as Android, on 8 December 2026: "works great", as before. The P-6 connected by itself and the delay started at 10 ms.

## The Looper window on the Mac (heard)

Go:Voices' own Mac shell, stamping with CoreMIDI's packet times and sending loop notes with CoreMIDI timestamps, in the Looper window (⇧⌘L), on 8 December 2026: "all good", the 10 ms delay sitting right.
