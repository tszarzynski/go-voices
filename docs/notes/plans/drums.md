# Drum kit editor

> **History.** Done and released (1.0, 6 Dec 2026). The ideas "noted for later" at the end are in [status.md](../status.md).

The person, 5 Dec 2026: "my main goal would be to be able to modify drums for sampling and making electronic music mostly"; the plan below: "i like it let's go".

## What a kit is (JUNO-DS MIDI Implementation, "Drum Common", "Drum Tone")
- Each part's kit is at its temporary patch + `10 00 00`: Drum Common `00 00 00` (name, level `0C`, output assign `11`; size `12`), its own MFX `00 02 00`, chorus `00 04 00`, reverb `00 06 00`.
- A drum tone per key, A0 to C8 (keys 21–108), at `00 10 00` + 2 × (key − 21) in the middle byte (7-bit carry: key 108 at `01 3E 00`), `01 43` bytes each:
  - name `00`–`0B`, assign type `0C` (multi/single), mute group `0D` (0–31);
  - level `0E`, coarse tune `0F` (the note the wave plays at), fine `10`, random pitch `11`, pan `12`, random pan `13`, alternate pan `14`, env mode `15`;
  - sends: dry `16`, chorus `17`, reverb `18`, (non-MFX) `19`/`1A`, output assign `1B`; bend range `1C`; receive expression, hold, pan mode `1D`–`1F`;
  - WMT velocity control `20` (off/on/random); waves 1–4 from `21`, `3E`, `5B`, `78`, `1D` bytes each: switch, wave L and R (4 × 4 bits at `+06`, `+0A`), gain, FXM switch/colour/depth, tempo sync, coarse, fine, pan, random pan, alternate pan, level, velocity range and fades;
  - pitch envelope `01 15`–`01 21`; filter `01 22`–`01 35` (type, cutoff, velocity curve and sens, resonance, envelope); amp `01 36`–`01 40` (velocity curve and sens, envelope times 1–4, levels 1–3); one-shot `01 41`; relative level `01 42`.
- No LFOs, step LFO or matrix control on a drum key; no sample start or reverse. The user kits' area (`40 00 00 00`, 8 kits) is in the map; the GO:KEYS has the 8 slots (see below).
- Banks on the JUNO-DS: user 86/0 (1–8), preset 86/64 (1–21), DS 86/65 (1–9), GM 120 (1–57). The catalogue has only 120/0 1 and 57.

## Steps
- [x] Probe: which kits the GO:KEYS has, by name (`tools/probes/drums.py kits`, 5 Dec 2026; `tools/probes/drum-kits-20261205-190444.json`) {#kits-probe}
  - **Preset 86/64, 1–19:** Pop Kit 1, Rock Kit, Brush Jz Kit, HipHop Kit, R&B Kit, Dance Kit 1–3, Pop Kit 2, Dance Kit 4, then Ambi versions of the first ten but Dance Kit 4 (11–19). 20 on: "<<No media>>" (an empty slot's name, not a kit).
  - **DS 86/65, 1–9:** StudioKt DS1, StudioKt DS2, EEU-Oriental, 808 Kit, 909 Kit, EDM Kit 1, EDM Kit 2, Drum&Bs Kit, DanceMixKit.
  - **GM2 120/0:** Standard 1, Room 9, Power 17, Electric 25, Analog 26, Jazz 33, Brush 41, Orchestra 49, SFX 57 (other programs fall back to the kit below).
  - **User 86/0, 1–8:** eight "INIT DRUMKIT": user kit slots exist. Whether they can be written and kept (`40 n0 00 00`) is a later probe.
  - 86/66: nothing.
- [x] Probe: the 808 Kit read whole (`drums.py kit`; every kit is in the scan below). Sizes in the map are 7-bit: a key is `01 43` = 195 bytes (the first run asked for 323 and timed out on every key, so no timing yet). {#kit-read}
  - Keys 31–100 hold drums; mute groups used for the hats (1), whistles, guiros, cuicas, triangles (2–5); one-shot on a kick and the hats.
  - **Waves past the 1,045 named:** the 808 kicks, snares and hats are group 1 waves 2096, 2103, 2109, 2184, 2185, 2190, 2191; `waves.tsv` names group 1 only up to 861. The editor must show unnamed waves by number; the kits' key names can name them (a later probe reading every kit).
- [x] Probe, by ear: a key's wave and amp envelope written, heard; pitch, mute group and one-shot left for the editor itself {#key-probe}
  - **A kit is picked by bank select and program change** (heard, 5 Dec 2026). Writing the bank to the part (`10 00 2n 04`), which works for a patch, loads the kit's data (it reads back) but the part goes on playing its old sound. Checked again 31 Dec 2026 as the app sends it now: a kit picked on part 2 beside part 1, and 909 Kit recalled onto part 1 after a grand, both play the kit ("drums, works").
  - **808 Kit's snare (key 38, wave 2190) is silent; with wave 761 (TR808 Snr 1) written to it, an 808 snare was heard** ("i think i heard 808 snare later on"). So the waves past the named list are likely missing on the GO:KEYS (JUNO-DS-only), the DS kits are partly silent here, and writing a key's wave works.
- [x] Probe: every kit's keys and waves (`drums.py scan`, `tools/probes/drum-scan-20261205-193340.json`). Keys only on waves past 861 (likely silent):
  - **Whole:** the 19 preset kits (86/64), the 9 GM2 kits (GM2 Analog is the 808 set on named waves), EDM Kit 2.
  - **Gaps, the main hits:** 808 Kit (7: kicks, snares, hats), 909 Kit (18: nearly everything), EDM Kit 1 (4: kick, snares, ride), Drum&Bs Kit (2: kick, snare), DanceMixKit (30).
  - **Nearly empty:** StudioKt DS1 and DS2 (74 of 79), EEU-Oriental (85 of 88).
  - So the catalogue adds the whole kits; the gapped ones only if the editor (or a shipped fix) fills their silent keys with named waves.
  - **Amp envelope heard** (GM2 Analog's snare, key 38, times 2–4 to 20/20/10 and levels 2–3 to 0, hidden from the listener): "went lower, quieter", i.e. its tail cut.
  - Aside: with zones 1 and 2 on, notes also went out on channel 5 (Phat Pad, zone off); the old seamless spare's leftover? To look at in the app.
- [x] Probe: a whole kit (88 keys × 195 bytes, one read each) takes **10.8 s** over Bluetooth, 0 lost. The app reads the key shown first, the rest after {#read-time}
- [x] Catalogue: the 27 whole kits it lacked in `catalogue/data/kits.tsv` (19 JUNO-DS presets, EDM Kit 2, GM2's Room, Power, Electronic, Analog, Jazz, Brush, Orchestra), a JUNO-DS Drums bank (MSB 86) in the tree; a kit told by bank (`Patch::kit`), so Mix Drum 1 and 2 (87/72) open in Layers and GM2's SFX Kit doesn't {#catalogue}
- [x] Hardware: a JUNO-DS kit and a new GM2 kit picked in the app play; Mix Drum 1's layers read ("works", 5 Dec 2026) {#catalogue-hardware}
- [x] Core: the kit model (a spec table per key on `codec`), reading, writing, resets, presets, Changed {#core}
  - [x] 1a: a part's kit read when the Layers tab shows one (`kit.rs`, `go_keys::read_kit`/`in_kit`/`kit_bytes`): common settings then 88 keys, replies matched per link with the sounds' (`Owed::kit`), a key usable as soon as it's back, asked again on coming back to it, forgotten with a new sound {#core-read}
  - [x] 1b: a key's settings (`KeyControl`, one table of where each lives: level, pitch, fine, random pitch, pan, random and alternate pan, mute group, assign type, one-shot, env mode, velocity control, sends, pitch envelope depth/attack/decay, filter type/cutoff/resonance/velocity/depth/envelope, amp velocity and envelope; each wave's switch, number, gain, coarse, fine, pan, level, velocity range) set on the key shown (`SelectKey`), written whole, put back by setting, key or all (Reset), kept between launches and in presets (`PartSetup::kit`), sent again after the kit, forgotten with a new sound. A wave's right channel and group aren't written yet {#core-edit}
- [x] Kit tab: pads named by drum, a key hit on the GO:KEYS selects it, Waves 1–4 → Pitch → Filter → Amp and a Key block (choke, trigger, sends), copy and paste a key {#ui}
  - [x] 2a: in the Layers tab for a kit (`KitView`): a pad per key with a drum (note, name, edited; right-click resets it), the key hit on the part's channel shown, cards for the key shown (Sound, Amp, Filter, Pitch envelope, Hits, Sends, each wave that plays, by name or "not on the GO:KEYS"); `Setting::Key` drives the knobs. Reads 4 blocks at a time (all 89 at once, the keyboard dropped some and the read started over, flashing), a lost block asked again alone, the key shown read next. Heard: "it works … i was able to change the sound" (5 Dec 2026) {#ui-first}
  - [x] 2b: a key's four waves chosen (step and picker, stereo pairs' right wave, switched on when chosen), reset whole ("it seems to work great", 5 Dec 2026) {#ui-waves}
  - [x] 2c: a Kit window, as Effects ("separate window"): pads in narrow columns beside the key shown, a line per wave (on, step, name, Choose, level, tune, pan), the key's cards in two columns; the Edit panel's tab called Kit, opening it. The person: "a bit disorganised … the tab should be called Kit and maybe open in a separate window"; built: "looks promising but may need some polishing" (5 Dec 2026) {#ui-window}
  - [x] 2d: the Part tab for a kit, by the probe below (no mono, glide, vibrato, scale tunings); envelopes drawn with all their times and levels; tooltips with Roland's names; the Changed tab's Kit list, each change put back alone; Compare plays the kit as made {#ui-next}
  - [x] 2f: a key copied and pasted whole (in a kit or across kits), Reset puts it back ("works", 5 Dec 2026); choke groups named on the keys and in the Hits card; Follow Keys to keep the key shown while playing; the strip scrolls only when a key is out of view, leaving two keys' room ("now it is great", 5 Dec 2026) {#ui-copy}
  - [x] 2e: polish: the keys as the keyboard's, across the top (whole octaves around the drums, names written down them, the mouse wheel scrolls them), the waves as a grid of cards, the key's cards two to a row, envelopes paired: "looks good" (5 Dec 2026) {#ui-polish}
- [x] Probe, by ear: the Part tab's settings on a kit (`drums.py part --set …`, GM2 Analog Kit on part 1, 5 Dec 2026) {#part-on-kit}
  - **Work on the whole kit:** cutoff ("i think so"), decay ("works"), attack (slowest: "pretty much went silent", the drum ends before it fades in), release ("worked, especially on the kick"), coarse tune (the same drums higher), octave (moves the keys: other drums).
  - **Nothing:** vibrato rate and depth ("no change i think"); drum keys have no LFO.
  - Not tried, left out for a kit as making no sense on one: mono, legato, glide, vibrato delay, temperament, stretch tune, analog feel. Kept untried: level, pan, sends, fine tune, velocity, resonance, bend range.
- [-] The kit's own MFX in the Effects window: dropped. Effect 1 and 2 already work on a kit's part; this would only edit the kit's built-in effect, used when the part's effect is left to the sound {#kit-mfx}
- [x] Electronic starting kits as presets (808, 909, long 808, lo-fi), tuned by ear {#kit-presets}
  - [x] The gapped kits made whole (`tools/kits/repair.py`, from `drums.py dump`: every byte of 808, 909, EDM 1, Drum&Bs): each silent key given the nearest wave the GO:KEYS has; the four kits in the catalogue, their presets "… Whole"
  - The 909 Kit's waves past 861 all silent ("i check all silent", 5 Dec 2026): of the 909, the GO:KEYS has only TR909 Kick 1–2 and Snr 1–2.
  - [x] 909 Kit Rebuilt ("i like it", 5 Dec 2026), built as the 909 made its sounds (research, 5 Dec 2026): toms two oscillators a fifth apart, the fifth quieter, through a low cutoff, pitch falling over 100–200 ms (Sound On Sound; emulations); clap analogue, a noise burst through band pass with a tail (the 808 clap built alike); rim three short pitched layers; hats and cymbals were samples (8 bits or so), so approximated: metallic noise, high pass with resonance, short envelopes, layered
  - [x] 808 Kit Long ("yeah sounds cool", 5 Dec 2026): the 808 Kit whole, C4–C6 a long 808 bass: a sine two octaves down for the note, the 808 kick on top at one pitch for the hit, a small pitch drop, sustain while held, one note at a time (mute group 7)
  - [x] Lo-fi Kit ("yup sounds good", 5 Dec 2026): the 808 Kit whole, every drum darker (low cutoff), its decay at 70 %, a little random pitch; Effect 1 Lo-fi compress (Lo-fi noise's crackle "gets a bit annoying after a while")
  - Uploading the missing waves: last resort, and likely impossible on the GO:KEYS (GO-61K): no wave expansion or sample import found for it (the GO:KEYS 3 and 5, ZEN-Core, take Roland's wave expansions), and the MIDI map has no wave memory.

Noted for later (5 Dec 2026):
- Not drums: a mute for each effect, to switch it off without losing its settings ("so i can disable without losing the settings").

Out of scope unless asked: playing a key from the app (the app would send notes).
