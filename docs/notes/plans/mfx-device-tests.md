# MFX: tests on the keyboard

> **History.** The run sheet used for the effects' keyboard tests (3–4 Dec 2026); every step was done.

The checks for the multi-effects that need a GO:KEYS, in the order to run them. The plan is [mfx.md](mfx.md); each step names the acceptance check or task it settles. Note what you hear against each step; the probe output goes in the files it saves.

## Before you start

- Connect the keyboard (USB is quickest; Bluetooth works with the default port name `GO:KEYS`). Quit Go:Voices while a probe runs: both talking to the keyboard at once confuses the reads.
- Run the probes from the repo's root, so the scan finds the catalogue: `python3 tools/probes/mfx.py …` (needs `pip install python-rtmidi`). Every probe that writes saves a snapshot first and puts it back when it stops, Ctrl-C included; `restore FILE` puts one back again.
- Its files (`mfx-snapshot-*.json`, `mfx-scan-*.json`) stay out of git.

## 1. Probes (about 15 minutes)

1. **The pads and the keyboard effect** `#mfx-pads` (biggest risk). `python3 tools/probes/mfx.py pads`. Read only. It prints the switches, sources and MFX3 first. Then hold each performance pad in turn for about 3 seconds and let go. It prints whatever changes, and anything the keyboard sends of itself.
   - Nothing changes: the pads use something else, and the keyboard effect is safe.
   - MFX3's type or settings change while a pad is held: the pads use it. The keyboard effect then needs to move, or give way while a pad is held.
2. **Which reverb send counts** `#fx-routing`. Pick a sound with no reverb of its own on part 1, then run `python3 tools/probes/mfx.py sends --unit 1`. It puts part 1 through a distortion on Effect 1 and cycles through three phases, about 4 seconds each, naming each as it starts:
   - A: the part's send up, the effect's down;
   - B: the effect's send up, the part's down;
   - C: both down.
   Play short notes and note which phases have reverb.
   - Reverb in A only: the part's sends count, and the sheet's lines are right.
   - Reverb in B only: the effect's own sends count. The effects then need Reverb and Chorus knobs of their own, and the lines change.
   - Both: they add up.
   Then run it again with `--unit 3` (a part straight to the keyboard effect).
3. **The factory sounds' effects** `#mfx-scan`. `python3 tools/probes/mfx.py scan`, about 10 minutes for all 1,383 sounds. It uses part 16, which plays no keys, and puts it back. Try `--limit 20` first to see that it reads. Then run:
   ```
   cargo run -q -p shared --example mfx_table > mfx-table.tsv
   python3 tools/probes/mfx.py summary mfx-scan-….json --table mfx-table.tsv
   ```
   This lists each of the app's 12 types: how many sounds use it, each slot's range and commonest value, and the app's label and default beside it. Send me the scan file; I'll check the layouts (Tape echo above all) and take the defaults from it.

## 2. By ear in Go:Voices

Open Effects (the toolbar button: its own window). Play through each step.

4. **Each type** `#mfx-types`. Part 1 on Effect 1. Pick each of the 12 types and turn each of its settings. Each should change the sound as its name says. Note any that do nothing or something else (for example, a rate that moves the depth).
5. **None and Effect 2** `#mfx-heard`. Part 1 on Effect 1 with a type picked: you hear it. Set part 1 to None and it's gone; set it to Effect 2 with a different type and you hear that one.
6. **Sound's** `#mfx-sounds-own`. Effect 1 on Sound's, with a sound that has its own effect (an organ with rotary, an e-piano with tremolo). You hear the sound's own effect. Pick another sound, and you hear that one's.
7. **The keyboard effect.** Give it a type: every part has it, whether through Effect 1, Effect 2 or none. Set it to Off and it's gone. Hold a pad while it's on (see step 1).
8. **Seamless switching** `#mfx-seamless`. Turn it on in the Keyboard sheet. Hold a chord through an effect and pick another sound. The held notes keep their effect, the new notes have the new sound's, and nothing drops out. Do it with Effect 1 on Sound's too.
9. **Reconnect and presets** `#mfx-presets`. Set an effect, unplug the keyboard and plug it back in: the effect is still there. Save a preset with an effect and recall another without one: the effect goes; recall the first and it comes back.
10. **The sheet against what you hear.** The lines join each part to the effect it plays through, and the faded blocks are the ones doing nothing.

## What to send back

- The output of steps 1 and 2 (copy from the terminal) and the scan file.
- For steps 4–10, what didn't sound as described.
