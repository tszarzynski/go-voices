# The GO:KEYS over MIDI: what we found

What Go:Voices relies on, and what we tried that didn't work. Most addresses come from [GO:Plus](https://github.com/waldt/goplus) (`goplus.py`). Everything marked *checked* was tried on a GO:KEYS (GO-61K, firmware 1.21) over Bluetooth MIDI from a Mac in November 2026. The code that writes these is in `shared/src/go_keys.rs` and `shared/src/part.rs`, and its tests compare the bytes with GO:Plus's own functions.

## How the app talks to the keyboard

Every message comes from the app's core, which decides what to send and when. crux-midi sends them one at a time, at most one every 10 ms per keyboard: faster bursts over Bluetooth lost messages, and one every 10 ms lost none, even across 15.5 KB. While a write waits its turn, a newer write to the same address takes its place, so a knob turned quickly sends only its latest value. Only Stop Sound skips the queue and goes at once. The shell passes the packets on.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "midi-path.svg"
</div>

### When the keyboard connects

There is no handshake: the app recognises the keyboard by its port's name. It turns Patch Remain on, then writes each part's sound and settings from its own state and switches the unused parts off. The effects, the tempo, reverb and chorus settings, and solo go only if the app has set them since launch; otherwise the keyboard keeps its own. Then it reads the keyboard's preferences, and the layers of the sound the Edit panel shows, if it's open, and of any part whose sound has a change the app holds only part of. With four parts, the writes come to about 1.6 KB in 105 messages.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "connecting.svg"
</div>

### Writes

Picking a sound and turning a knob are writes, and the keyboard answers neither. Part 1's sound goes by bank select and program change, and with more than one part also by a DT1 to its patch; the other parts' go by the DT1 alone (`10 00 2n 04`). On connecting or recalling a preset, every part gets the DT1 alone. The part's own settings follow the sound, because the keyboard may reset them. The first sound picked goes at once; after it, at most one sound goes every 100 ms, the newest picked. While you drag a knob, the Mac shell reports its value at most every 40 ms, then the final one. A value that takes several bytes is always written whole: the keyboard ignores half of one.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "writing.svg"
</div>

Undo writes too. It compares what was sent before and after the step and sends only the messages that differ.

### Reads

The app reads a sound's layers, a drum kit's keys, and the keyboard's preferences. A sound is six blocks, asked for in order and answered in order. If an answer is skipped, the whole read is asked again, up to twice more. A kit is 89 blocks, asked for at most four at a time; a block that gets no answer within 1.5 s is asked again. A whole kit takes about 11 s over Bluetooth.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "reading.svg"
</div>

### What the app can't see

Apart from the notes you play, on each sounding part's channel, the red pad's CC 1 and pitch bend, the silver pad's pitch bend, and a reset from the other performance pads (CC 1 at 0, bend centred), the keyboard sends nothing by itself. It doesn't say which parts are sounding, and changes made on its own panel and menus don't reach the app: Func with the red pads switches Effect 3 on and off without a message. The app asks for the preferences again when the Devices sheet opens, in case the keyboard's menu changed them.

## Connecting

- Over Bluetooth on the Mac, the port is called **`GO:KEYS MIDI Bluetooth`**. The app connects by itself only to ports whose name contains `GO:KEYS`; other MIDI gear is listed in the Devices sheet and connects only when tapped.
- The keyboard sends what you play (note on/off on each active part's channel), and answers SysEx read requests (RQ1).
- A program change on the MIDI channel (default 1) with bank select (CC 0 / CC 32) changes **part 1** only.

## Roland SysEx

- **Write (DT1):** `F0 41 10 00 00 00 3C 12 <address, 4 bytes> <data> <checksum> F7`.
- **Read (RQ1):** `F0 41 10 00 00 00 3C 11 <address> <size, 4 bytes> <checksum> F7`. The keyboard answers with a DT1.
- **Checksum:** `(128 − (sum of the address and data bytes) mod 128) & 0x7F`.
- **Model IDs:** `00 00 00 3C` is the GO:KEYS and `00 00 00 3D` the GO:PIANO. The GO keyboards also answer to `00 00 00 28`, whose map isn't known.
- **Values:** signed values are written with an offset of 64 (0 is 64). Glide time is two 4-bit bytes, high then low.

## The temporary performance (`10 00 xx xx`)

The keyboard plays a JUNO-DS-style performance of 16 parts. Each part has a patch, a zone (whether the keys play it, which keys, the octave) and settings.

### Part n: `10 00 (20 + n − 1) xx`

| Offset | Setting | Values | Power-on value (checked) |
|---|---|---|---|
| `04–06` | Patch: bank MSB, LSB, program − 1 | | |
| `07` | Level | 0–127 | 100 |
| `08` | Pan | 0–127, 64 centre | 64 |
| `09` | Coarse tune | ±48 semitones, +64 | 0 |
| `0A` | Fine tune | ±50 cents, +64 | 0 |
| `0B` | Mono/poly | 0 mono, 1 poly, 2 the sound's own | 2 |
| `0C` | Legato | 0 off, 1 on, 2 the sound's own | 2 |
| `0D` | Bend range | 0–24 semitones; 25 the sound's own (Parameter Guide p. 21: PAT), not yet heard on the GO:KEYS | 2 |
| `0E` | Glide (portamento) | 0 off, 1 on, 2 the sound's own | **0** (GO:Plus says 2) |
| `0F–10` | Glide time | 0–127, 128 the sound's own; two 4-bit bytes | **0** (GO:Plus says 128) |
| `11` | Cutoff offset | ±64, +64 | 0 |
| `12` | Resonance offset | ±64, +64 | 0 |
| `13` | Attack offset | ±64, +64 | 0 |
| `14` | Release offset | ±64, +64 | 0 |
| `16` | Velocity sensitivity offset | ±63, +64 | 0 |
| `1D` | Chorus send | 0–127 | 0 |
| `1E` | Reverb send | 0–127 | **50, 60, 75, 75** on parts 1–4 (GO:Plus says 0) |
| `21` | Decay offset | ±64, +64 | 0 |
| `22–24` | Vibrato rate, depth, delay | ±64, +64 | 0 |
| `25–30` | Scale tune, C to B | ±64 cents each, +64 | 0 |

- **"From sound" (decided 9 December 2026).** The app shows **From sound** for two kinds of setting, and keeps it for both:
  - **The keyboard's own "the sound's" values:** mono/poly, legato and glide (2), glide time (128) and bend range (25) here; an effect's type (MFX source, `10 00 00 30–32`) and the reverb and chorus types (Chorus and Reverb Source, Performance Common `33`, `34`). Each makes the part follow its sound, and keep following when the sound changes, bringing all of the sound's own settings with it (for an effect, its type and every parameter). Writing the sound's number instead would freeze it: a new sound would keep the old one's.
  - **Settings inside the sound that the Part tab sets:** analog feel (common `15`), stretch tuning (`14`), legato retrigger (`18`) and the glide's mode, type and start (`1A` on). The keyboard has no "the sound's" value for these, so From sound is the app's own: it writes nothing, and the sound plays as it was made (`Control::sound_s` in `shared/src/part.rs`). Showing the sound's real value instead was looked at and left: the sound is read only while the Layers tab or Layers Editor shows it, so the Part tab would need a read of every sound picked; and the read comes after the app has written its changes, so an edited setting reads back as the edit, not the sound's own, and would need the sound read again after every Reset.
- **Checked by ear:** every setting above that the Edit panel offers. Changing the program (a pick) doesn't reset them; the app sends them again after a new sound anyway.
- **No stepped (chromatic) glide:** the JUNO-DS's portamento only slides smoothly, by rate or in a set time (Parameter Guide p. 4: type RATE or TIME, start PITCH or NOTE). The guide's one "CHROMATIC" is the vocal Auto-Pitch's scale (p. 30), for a mic input. A glissando in semitone steps, as the Yamaha CS01 has, would have to come from the app (pitch bend stepped between joined notes, which with the keys playing locally would sound the new note first) or be faked in a sound (a key-triggered step LFO on pitch); neither tried (4 December 2026).
- **Power-on values** were read with GO:Plus (`goplus.py --model GK part get N`) after switching the keyboard off and on. The app's RESET goes back to these, and reading part 1 back after a RESET confirmed them.

### Zone n: `10 00 (50 + n − 1) xx`

| Offset | Setting |
|---|---|
| `00` | Octave shift, ±3, +64 |
| `01` | On (the keys play the part) or off |
| `0C`, `0D` | Lowest and highest key (MIDI notes) |

- **Split and layer (checked):** two zones on, over different or the same keys.
- **Seamless switching (checked):** with part 3 set to a new sound and its zone off, switching zone 3 on and zone 1 off while a chord is held:
  - the held chord keeps its sound and releases normally;
  - the next notes play only the new sound.
  
  Go:Voices' seamless switching swapped each part with a spare this way (part 1 with 5 … 4 with 8) until 5 December 2026, when Patch Remain replaced it (see "Checked against the JUNO-DS documents"). **Not checked with a sustain pedal**, where lifting the pedal may not reach the old part.
- **With no zone 1–4 on, the keys play part 1 anyway (heard, 4 December 2026).** With zone 1 off and zone 5 on (seamless switching's spare), new notes played part 1's old sound too, and the keyboard sent them on channels 1 and 5; silencing part 1 took the old sound away. With zone 3 on instead of 5, only part 3 played. With zone 1 **on but over note 0 alone** (`0C`–`0D` = 0, 0) and zone 5 on, only part 5 played, and the notes went out on channel 5 alone. So the app parks a spare that way rather than switching it off.
- **The JUNO-DS CHORUS's order (heard, 4 December 2026):** from `04`: filter, cutoff, pre-delay, **the rate's Hz/note switch**, the rate in Hz (0.05 Hz steps), the rate as a note, depth, phase, feedback. The Parameter Guide's list (p. 58) leaves the switch out. With the layers open to the chorus, 0, 8, 20, 10, 127, 90, 0 (the guide's order: rate 10, depth 127) gave no clear chorus; 0, 8, 20, 0, 10, 0, 127, 90, 0 a clear slow one. So the app's Juno chorus had written its depth as 0.
- **A sound's layers gate the chorus (heard, 4 December 2026).** Each tone has its own sends (Patch Tone `0C` dry, `0D` chorus and `0E` reverb when its output goes to the MFX, `0F` and `10` when not). JUNO Piano 1 reads `0D` = 0 on all four tones (`0F` = 127), and the part goes to the MFX, so the part's chorus send (`1D`) at 127 gave no chorus at all, with the GM2 or the JUNO-DS CHORUS, every MFX bypassed or not, in five runs. With the four tones' `0D` (and `0F`) at 127, the GM2 chorus was heard at once ("yup i defo heard it now"). So the part's send only scales what the layers send.
- **Chain (TYPE11) heard (4 December 2026):** part 1 into MFX1 heard MFX2's rotary; into MFX2, MFX1's distortion went and the rotary stayed; into MFX3, only MFX3's tremolo. **An MFX's own reverb send still works mid-chain:** with part 1 into MFX1, MFX1's reverb send at 127 (part's, MFX2's and MFX3's at 0) gave a reverb tail, and at 0 the sound changed (the reverb gone). So the window's "what comes out of this effect goes to the reverb" holds in a chain too.
- **Chain (TYPE11) and an effect copying a sound (heard, 4 December 2026, not understood):** with part 1 into MFX1, MFX2 copying part 5's sound (`10 00 00 31` = 5) changed what part 1 sounded like, so a part goes through a later MFX's copied effect. With Fuzz Gtr written to part 5 (its zone parked), part 1 went silent in the chain and sounded in TYPE08; still silent with MFX2's switch (`01 00 00 0B`) at 0, and with MFX2 at source 0, type 0 (Thru).
- The keyboard went on sending notes on channel 1 after zone 1 was switched off. Its MIDI output doesn't show which parts actually sound.

### Performance chorus and reverb (JUNO-DS addresses, not in GO:Plus)

| Address | Setting | Read on the GO:KEYS |
|---|---|---|
| `10 00 04 00` | Chorus type | 3 |
| `10 00 04 01` | Chorus level | 127 |
| `10 00 06 00` | Reverb type | 3 |
| `10 00 06 01` | Reverb level | 24 |
| `10 00 06 03…` | Reverb parameters (4-bit groups) | `08 00 00 0A`… |

- **Levels: checked.** They write, read back, and are audible: an A/B test of reverb level 0 and 127 every 3 seconds.
- **Types: heard once their parameters are written.** Writing the reverb type alone (0–7) changed nothing, in two runs by ear. A type takes effect with its parameters written too: the reverb's DELAY and the JUNO-DS's own chorus were both heard that way (see "Delay through the chorus" and "The chorus" below).

### Multi-effects (MFX): three units, JUNO-DS addresses

The GO:KEYS runs the JUNO-DS performance's three multi-effects (MIDI Implementation p. 20 onwards; types and parameters in the Parameter Guide, pp. 24 and 40–57). Read and heard on 3 December 2026 with `tools/probes/mfx.py` (everything restored after).

| Address | Setting | Read on the GO:KEYS |
|---|---|---|
| `01 00 00 0A–0C` | Setup: MFX1–3 switch | 1, 1, 0 |
| `10 00 00 30–32` | MFX1–3 source: 0 the performance's settings, n part n's sound's own MFX | 1, 2, 0 |
| `10 00 00 0D` | MFX1 control channel (16 = off) | 16 (read after switching on, 4 Dec 2026) |
| `10 00 00 35–36` | MFX2–3 control channel (16 = off) | 16, 16 |
| `10 00 00 37` | MFX structure, how the units connect (0–15 for TYPE01–16) | 7 (TYPE08) |
| `10 00 02 00` / `08 00` / `0A 00` | MFX1 / MFX2 / MFX3, `91` bytes each | MFX3: SUPER FILTER, high-pass, its switch off |
| Part `1F` | Output assign: 0 MFX, 1 A (direct), … 13 the sound's | **0** on parts 1–8 (GO:Plus says 1) |
| Part `20` | Output MFX select: MFX1–3 | 1, 2, 3, 3, then 3 on parts 5–8 |

- **An MFX block:**
  - type `00` (0 THRU … 80 BIT CRUSHER);
  - dry (output) level `01`, chorus and reverb sends `02`/`03`, output assign `04`;
  - four controls from `05` (source, sens as 1–127), the source being off, a CC, bend, aftertouch or SYS CTRL 1–4 as for matrix control; then the parameter each control drives, `0D…10`: 0 off, or n for the type's n-th setting the Parameter Guide marks `#` (a `#1`/`#2` pair as one; Step Reset last for the step types). The app's lists are `mfx::EffectType::controls`. A control only moves its setting from a controller sent on its MFX's control channel; the app sets it to the channel of the first part through the effect that the keys play, or, with none (its parts MIDI only), of the first part the keys play, as the pads send only on those (D-65);
  - 32 parameters from `11`, 4 nibbles each, value + 32768. A sound's own MFX is the same block at `11 …02 00` in its patch.
- **The parameters are the Parameter Guide's list in order, with two hidden things:**
  - A rate that can be a note value takes 3 slots: a Hz/note switch, the Hz value, the note value. SUPER FILTER read type 2 (HPF), slope 2 (−36 dB), cutoff 60, resonance 20, gain 0, modulation off, wave 0, rate note (1), 128, 18, depth 127, attack 0, level 127.
  - ±15 dB gains are written 0–30. DISTORTION as read in SH Sqr Lead: drive 111, amp type 1 (BUILT-IN), low gain 18 (+3 dB), high gain 15 (0 dB), pan 64, level 34.
  - Slots past a type's own list keep leftovers from earlier types, so write a type's whole list.
- **Heard:**
  - **Flanger EP's own 2BAND FLANGER,** with part 1 switched between MFX (0) and direct (1) every 3 seconds.
  - **SH Sqr Lead's own DISTORTION:** the same test on part 2 through MFX2 (its Setup switch already on). Which part the keys were playing wasn't checked, so this needs repeating.
  - **A DISTORTION written by the script** (type 36 and its six parameters, above) into MFX3 is heard.
  - **MFX3 is after MFX1:** only zone 1 was on, part 1 going to MFX1. Toggling part 3's output changed nothing, but switching MFX3's type between DISTORTION and THRU did. So with structure TYPE08, MFX3 processes what comes out of MFX1, and likely MFX2's too.
- **Found since (3–4 December 2026, `tools/probes/mfx.py`):**
  - **The Setup switches matter:** an MFX whose switch is off isn't heard.
  - **Func + the red pads use MFX3:** they switch it on and off (Setup `0C`) and write its third parameter, without sending anything. The app's Effect 3 is MFX3, so the pads change it unseen (said in the guide and on its card).
  - **The sends:** a part's chorus and reverb sends take the part before its MFX; an MFX's own sends (`02`/`03`) take what comes out of it. Both count, and they add up.
  - **The layouts:** a scan of every factory sound's MFX (`mfx scan`, 1,383 sounds) matches the Parameter Guide's lists, slot for slot, with the hidden switch-and-note slots above. A time that can be a note takes 3 slots as a rate does (switch, ms, note).
- **Structure TYPE11, effects in a row (heard, 4 December 2026, `tools/probes/mfx.py chain`):** `37` = 10, a distortion in one unit and THRU in the others, part 1 into one unit (its Output MFX Select), three 20 s runs, which one hidden from the listener:
  - distortion in MFX1, part into MFX1: distorted;
  - distortion in MFX1, part into MFX2: **clean**, so a part sent to MFX2 joins the row there and skips MFX1;
  - distortion in MFX3, part into MFX1: distorted, so what goes in at MFX1 comes out through MFX3.
  - So a part's effect choice is where it joins the row. Not tried: a part into MFX2 heard through MFX3 (expected from the guide's diagram), and the other 15 types.
- **MFX controls, heard (4 December 2026):**
  - The red pad (CC 1) moving Rotary's Level on Effect 1 and on Effect 3 (its control channel off before the app set it): quieter while held, back when let go.
  - On a switch (Rotary's Speed, Slow/Fast) a control flips it each time CC 1 rises past halfway, rather than following it: hold for fast, stays fast when let go, the next press slows it.
  - The silver pad (bend) moving Rotary's Level, amount −63: quieter to the right, louder to the left, both ways from its middle. With the part's Bend range at 0 the pitch stays put and the level still follows.
  - The red pad sends CC 1 back to 0 within half a second of letting go (`tools/probes/mfx.py listen`).
- **Matrix control from velocity, heard (4 December 2026):** a route from Velocity (102) to Pitch, +63, made hard and soft notes clearly differ in pitch.
- **Not yet known:**
  - the other 15 structures;
  - Effect 2's controls by ear (Effect 1's and Effect 3's were heard, below).

### MFX types the app writes

56 of the 80. Each type's parameters by slot, as the app writes them; "checked against" is a factory sound read from the keyboard that the app's tests write back slot for slot ("factory scan": the first 12, checked against the scan as a whole; "guide only": no factory sound uses it, so its slots were checked by ear alone). The nine added in December 2026 (15, 16, 42, 58, 59, 60, 63, 65, 80) are laid out by the guide's lists, as the scan found every type, and were heard on 14 December 2026; their starting values are the INTEGRA-7 Editor's where it has the type (Ring mod, Gate, Bit crusher), otherwise the app's own. Setting a type over MIDI doesn't load its starting values: the 32 parameters stay as they were (`mfx.py types`, 14 December 2026), so the app writes them whole. Not listed: the rest, mostly variants (2-band, 3D and step versions, chained pairs), the vocoder (it needs an input) and types no factory sound uses.

| No. | Guide name | App name | Parameters by slot (0 = byte `11`) | Checked against | Heard |
|---|---|---|---|---|---|
| 1 | EQUALIZER | Equalizer | 0 Low freq; 1 Low gain; 2 Mid 1 freq; 3 Mid 1 gain; 4 Mid 1 Q; 5 Mid 2 freq; 6 Mid 2 gain; 7 Mid 2 Q; 8 High freq; 9 High gain; 10 Level | 88StageGrand | yes |
| 2 | SPECTRUM | Spectrum | 0 250 Hz; 1 500 Hz; 2 1 kHz; 3 1.25 kHz; 4 2 kHz; 5 3.15 kHz; 6 4 kHz; 7 8 kHz; 8 Q; 9 Level | StageEP Trem | yes |
| 3 | ISOLATOR | Isolator | 0 Low; 1 Mid; 2 High; 3 Anti-phase low; 4 Anti-phase low level; 5 Anti-phase mid; 6 Anti-phase mid level; 7 Low boost; 8 Low boost level; 9 Level | Mellow Tron | yes |
| 4 | LOW-BOOST | Low boost | 0 Frequency; 1 Boost; 2 Width; 3 Low gain; 4 High gain; 5 Level | Fretless Bs1 | yes |
| 5 | SUPER-FILTER | Super filter | 0 Filter; 1 Slope; 2 Cutoff; 3 Resonance; 4 Gain; 5 Sweep; 6 Wave; 7–9 Rate (switch, Hz, note); 10 Depth; 11 Attack; 12 Level | factory scan | yes |
| 6 | STEP-FILTER | Step filter | 0–15 Steps 1–16; 16–18 Rate (switch, Hz, note); 19 Attack; 20 Filter; 21 Slope; 22 Resonance; 23 Gain; 24 Level | Trevor's Pad | yes |
| 7 | ENHANCER | Enhancer | 0 Sensitivity; 1 Amount; 2 Low gain; 3 High gain; 4 Level | JUNO Piano 2 | yes |
| 8 | AUTO-WAH | Auto wah | 0 Filter; 1 Manual; 2 Peak; 3 Sensitivity; 4 Polarity; 5–7 Rate (switch, Hz, note); 8 Depth; 9 Phase; 10 Low gain; 11 High gain; 12 Level | Psycho EP 1 | yes |
| 9 | HUMANIZER | Humanizer | 0 Drive on; 1 Drive; 2 Vowel 1; 3 Vowel 2; 4–6 Rate (switch, Hz, note); 7 Depth; 8 Sync to notes; 9 Threshold; 10 Manual; 11 Low gain; 12 High gain; 13 Pan; 14 Level | Green Bullet | yes |
| 10 | SPEAKER-SIM | Speaker simulator | 0 Speaker type; 1 Mic distance; 2 Mic level; 3 Direct level; 4 Level | StageCabinet | yes |
| 11 | PHASER | Phaser | 0 Stages; 1 Manual; 2–4 Rate (switch, Hz, note); 5 Depth; 6 Polarity; 7 Resonance; 8 Cross feedback; 9 Mix; 10 Low gain; 11 High gain; 12 Level | factory scan | yes |
| 14 | INFINITE-PHASER | Infinite phaser | 0 Mode; 1 Speed; 2 Resonance; 3 Mix; 4 Pan; 5 Low gain; 6 High gain; 7 Level | Phase Lead | yes |
| 15 | RING-MOD | Ring mod | 0 Frequency; 1 Sensitivity; 2 Polarity; 3 Low gain; 4 High gain; 5 Balance; 6 Level | guide only | yes |
| 16 | STEP-RING-MOD | Step ring mod | 0–15 Steps; 16–18 Rate (switch, Hz, note); 19 Attack; 20 Low gain; 21 High gain; 22 Balance; 23 Level | guide only | yes |
| 17 | TREMOLO | Tremolo | 0 Wave; 1–3 Rate (switch, Hz, note); 4 Depth; 5 Low gain; 6 High gain; 7 Level | factory scan | yes |
| 18 | AUTO-PAN | Auto pan | 0 Wave; 1–3 Rate (switch, Hz, note); 4 Depth; 5 Low gain; 6 High gain; 7 Level | factory scan | yes |
| 19 | STEP-PAN | Step pan | 0–15 Steps 1–16; 16–18 Rate (switch, Hz, note); 19 Attack; 20 Sync to notes; 21 Threshold; 22 Level | guide only | yes |
| 20 | SLICER | Slicer | 0–15 Steps 1–16; 16–18 Rate (switch, Hz, note); 19 Attack; 20 Sync to notes; 21 Threshold; 22 Mode; 23 Shuffle; 24 Level | factory scan | yes |
| 21 | ROTARY | Rotary | 0 Speed; 1 Woofer slow; 2 Woofer fast; 3 Woofer accel; 4 Woofer level; 5 Tweeter slow; 6 Tweeter fast; 7 Tweeter accel; 8 Tweeter level; 9 Separation; 10 Level | factory scan | yes |
| 22 | VK-ROTARY | VK rotary | 0 Speed; 1 Brake; 2 Woofer slow; 3 Woofer fast; 4 Woofer up; 5 Woofer down; 6 Woofer level; 7 Tweeter slow; 8 Tweeter fast; 9 Tweeter up; 10 Tweeter down; 11 Tweeter level; 12 Spread; 13 Low gain; 14 High gain; 15 Level; 16 Cabinet | GT Org Stack | yes |
| 23 | CHORUS | Chorus | 0 Filter; 1 Cutoff; 2 Pre-delay; 3–5 Rate (switch, Hz, note); 6 Depth; 7 Phase; 8 Low gain; 9 High gain; 10 Balance; 11 Level | factory scan | yes |
| 24 | FLANGER | Flanger | 0 Filter; 1 Cutoff; 2 Pre-delay; 3–5 Rate (switch, Hz, note); 6 Depth; 7 Phase; 8 Feedback; 9 Low gain; 10 High gain; 11 Balance; 12 Level | factory scan | yes |
| 26 | HEXA-CHORUS | Hexa-chorus | 0 Pre-delay; 1–3 Rate (switch, Hz, note); 4 Depth; 5 Pre-delay spread; 6 Depth spread; 7 Pan spread; 8 Balance; 9 Level | FM EP 1 | yes |
| 28 | SPACE-D | Space-D | 0 Pre-delay; 1–3 Rate (switch, Hz, note); 4 Depth; 5 Phase; 6 Low gain; 7 High gain; 8 Balance; 9 Level | R&B Organ 1 | yes |
| 29 | 3D-CHORUS | 3D chorus | 0 Filter; 1 Cutoff; 2 Pre-delay; 3–5 Rate (switch, Hz, note); 6 Depth; 7 Phase; 8 Output mode; 9 Low gain; 10 High gain; 11 Balance; 12 Level | Masked Opera | yes |
| 35 | OVERDRIVE | Overdrive | 0 Drive; 1 Amp; 2 Low gain; 3 High gain; 4 Pan; 5 Level | factory scan | yes |
| 36 | DISTORTION | Distortion | 0 Drive; 1 Amp; 2 Low gain; 3 High gain; 4 Pan; 5 Level | factory scan | yes |
| 37 | VS-OVERDRIVE | VS overdrive | 0 Drive; 1 Tone; 2 Amp on; 3 Amp; 4 Low gain; 5 High gain; 6 Pan; 7 Level | SuperDistOrg | yes |
| 38 | VS-DISTORTION | VS distortion | 0 Drive; 1 Tone; 2 Amp on; 3 Amp; 4 Low gain; 5 High gain; 6 Pan; 7 Level | Punker 1 | yes |
| 39 | GUITAR-AMP-SIM | Guitar amp | 0 Pre-amp; 1 Amp type; 2 Volume; 3 Master; 4 Gain; 5 Bass; 6 Middle; 7 Treble; 8 Presence; 9 Bright; 10 Speaker; 11 Speaker type; 12 Mic distance; 13 Mic level; 14 Direct level; 15 Pan; 16 Level | Dist Bee | yes |
| 40 | COMPRESSOR | Compressor | 0 Attack; 1 Threshold; 2 Post gain; 3 Low gain; 4 High gain; 5 Level | Crummy Organ | yes |
| 41 | LIMITER | Limiter | 0 Release; 1 Threshold; 2 Ratio; 3 Post gain; 4 Low gain; 5 High gain; 6 Level | Harpsy Clavi | yes |
| 42 | GATE | Gate | 0 Threshold; 1 Mode; 2 Attack; 3 Hold; 4 Release; 5 Balance; 6 Level | guide only | yes |
| 43 | DELAY | Delay | 0–2 Left (switch, ms, note); 3–5 Right (switch, ms, note); 6 Left phase; 7 Right phase; 8 Feedback mode; 9 Feedback; 10 Damping; 11 Low gain; 12 High gain; 13 Balance; 14 Level | factory scan | yes |
| 44 | LONG-DELAY | Long delay | 0–2 Time (switch, ms, note); 3 Phase; 4 Feedback; 5 Damping; 6 Pan; 7 Low gain; 8 High gain; 9 Balance; 10 Level | guide only | yes |
| 46 | MOD-DELAY | Mod delay | 0–2 Left (switch, ms, note); 3–5 Right (switch, ms, note); 6 Feedback mode; 7 Feedback; 8 Damping; 9–11 Rate (switch, Hz, note); 12 Depth; 13 Phase; 14 Low gain; 15 High gain; 16 Balance; 17 Level | EP Stack | yes |
| 47 | 3TAP-PAN-DELAY | 3-tap delay | 0–2 Left (switch, ms, note); 3–5 Right (switch, ms, note); 6–8 Centre (switch, ms, note); 9 Feedback; 10 Damping; 11 Left level; 12 Right level; 13 Centre level; 14 Low gain; 15 High gain; 16 Balance; 17 Level | AmbientPiano | yes |
| 50 | REVERSE-DELAY | Reverse delay | 0 Threshold; 1–3 Reverse (switch, ms, note); 4 Reverse feedback; 5 Reverse damping; 6 Reverse pan; 7 Reverse level; 8–10 Delay 1 (switch, ms, note); 11–13 Delay 2 (switch, ms, note); 14–16 Delay 3 (switch, ms, note); 17 Feedback; 18 Damping; 19 Delay 1 pan; 20 Delay 2 pan; 21 Delay 1 level; 22 Delay 2 level; 23 Low gain; 24 High gain; 25 Balance; 26 Level | Meditate Pno | yes |
| 51 | SHUFFLE-DELAY | Shuffle delay | 0–2 Time (switch, ms, note); 3 Shuffle; 4 Acceleration; 5 Feedback; 6 Damping; 7 Pan A; 8 Pan B; 9 Level A; 10 Level B; 11 Low gain; 12 High gain; 13 Balance; 14 Level | guide only | yes |
| 52 | 3D-DELAY | 3D delay | 0–2 Left (switch, ms, note); 3–5 Right (switch, ms, note); 6–8 Centre (switch, ms, note); 9 Feedback; 10 Damping; 11 Left level; 12 Right level; 13 Centre level; 14 Output mode; 15 Low gain; 16 High gain; 17 Balance; 18 Level | Himalaya Ice | yes |
| 53 | ANALOG-DELAY | Analog delay | 0–2 Time (switch, ms, note); 3 Acceleration; 4 Feedback; 5 Damping; 6 Low gain; 7 High gain; 8 Balance; 9 Level | Repertition | yes |
| 54 | ANALOG-LONG-DELAY | Analog long delay | 0–2 Time (switch, ms, note); 3 Acceleration; 4 Feedback; 5 Damping; 6 Pan; 7 Low gain; 8 High gain; 9 Balance; 10 Level | guide only | yes |
| 55 | TAPE-ECHO | Tape echo | 0 Heads; 1 Repeat rate; 2 Intensity; 3 Bass; 4 Treble; 5 Head S pan; 6 Head M pan; 7 Head L pan; 8 Distortion; 9 Wow rate; 10 Wow depth; 11 Echo level; 12 Direct level; 13 Level | factory scan | yes |
| 56 | LOFI-NOISE | Lo-fi noise | 0 Lo-fi; 1 Post filter; 2 Cutoff; 3 Noise; 4 Noise filter; 5 Noise level; 6 Disc; 7 Disc filter; 8 Disc level; 9 Hum; 10 Hum filter; 11 Hum level; 12 Low gain; 13 High gain; 14 Balance; 15 Level | guide only | yes |
| 57 | LOFI-COMPRESS | Lo-fi compress | 0 Pre-filter; 1 Lo-fi; 2 Post filter; 3 Cutoff; 4 Low gain; 5 High gain; 6 Balance; 7 Level | LoFi PercOrg | yes |
| 58 | LOFI-RADIO | Lo-fi radio | 0 Lo-fi; 1 Post filter; 2 Cutoff; 3 Detune; 4 Noise level; 5 Low gain; 6 High gain; 7 Balance; 8 Level | guide only | yes |
| 59 | TELEPHONE | Telephone | 0 Voice quality; 1 Treble; 2 Balance; 3 Level | guide only | yes |
| 60 | PHONOGRAPH | Phonograph | 0 Distortion; 1 Frequency range; 2 Disc type; 3 Scratch; 4 Dust; 5 Hiss; 6 All noise; 7 Wow; 8 Flutter; 9 Random; 10 All wow & flutter; 11 Balance; 12 Level | guide only | yes |
| 61 | PITCH-SHIFTER | Pitch shifter | 0 Pitch; 1 Fine; 2–4 Delay (switch, ms, note); 5 Feedback; 6 Low gain; 7 High gain; 8 Balance; 9 Level | Scatter | yes |
| 62 | 2VOI-PCH-SHIFTER | 2-voice pitch shifter | 0 Pitch 1; 1 Fine 1; 2–4 Delay 1 (switch, ms, note); 5 Feedback 1; 6 Pan 1; 7 Level 1; 8 Pitch 2; 9 Fine 2; 10–12 Delay 2 (switch, ms, note); 13 Feedback 2; 14 Pan 2; 15 Level 2; 16 Low gain; 17 High gain; 18 Balance; 19 Level | Sax Sect. 1 | yes |
| 63 | STEP-PCH-SHIFTER | Step pitch shifter | 0–15 Steps (−24…+12, written 0–36); 16–18 Rate (switch, Hz, note); 19 Attack; 20 Gate time; 21 Fine; 22–24 Delay (switch, ms, note); 25 Feedback; 26 Low gain; 27 High gain; 28 Balance; 29 Level | guide only | yes |
| 64 | REVERB | Room & hall | 0 Room; 1 Pre-delay; 2 Time; 3 Damping; 4 Low gain; 5 High gain; 6 Balance; 7 Level | Farewell | yes |
| 65 | GATED-REVERB | Gated reverb | 0 Type; 1 Pre-delay; 2 Gate time (5–500 ms as 0–99 in 5 ms steps: heard from barely there to about half a second); 3 Low gain; 4 High gain; 5 Balance; 6 Level | guide only | yes |
| 75 | CHORUS>DELAY | Chorus → delay | 0 Pre-delay; 1–3 Rate (switch, Hz, note); 4 Depth; 5 Chorus balance; 6–8 Time (switch, ms, note); 9 Feedback; 10 Damping; 11 Delay balance; 12 Level | guide only | yes |
| 78 | SYMPATHETIC-RESO | Sympathetic reso | 0 Depth; 1 Damper; 2 Pre low pass; 3 Pre high pass; 4 Peak freq; 5 Peak gain; 6 Peak Q; 7 Damping; 8 Low damping; 9 Lid; 10 EQ low freq; 11 EQ low gain; 12 EQ mid freq; 13 EQ mid gain; 14 EQ mid Q; 15 EQ high freq; 16 EQ high gain; 17 Level | Warm Tune | yes |
| 80 | BIT-CRUSHER | Bit crusher | 0 Sample rate; 1 Bit reduction; 2 Filter; 3 Level (the guide lists no EQ, unlike the INTEGRA-7; Level at 0 heard silent) | guide only | yes |

## Each part's sound: the temporary patch (`11 …`, JUNO-DS layout)

The GO:KEYS takes the JUNO-DS's full patch map. [GO Tone Bridge](https://github.com/madbadware/go-tone-bridge) relies on this to let Roland's JUNO-DS Tone Manager edit GO:KEYS sounds, and GO:Plus calls this address `PATCH_ADDRESS_BASE`. The layout is in Roland's [JUNO-DS MIDI Implementation](https://static.roland.com/assets/media/pdf/JUNO-DS_MIDI_Imple_eng02_W.pdf) ("Patch Common", "Patch TMT", "Patch Tone").

- **Part n's patch:** `11 00 00 00` + (n − 1) × `00 20 00 00`. Part 1 is at `11 00 …`, part 2 at `11 20 …`, part 3 at `11 40 …`, part 4 at `11 60 …`, part 5 at `12 00 …`. A drum kit is at `+10 00 00` instead.
- **Blocks:**

  | Offset | Block | Size |
  |---|---|---|
  | `00 00 00` | Common | `50` |
  | `00 02 00` | The sound's own MFX (see "Multi-effects" above) | `01 11` |
  | `00 04 00` | Chorus | |
  | `00 06 00` | Reverb | |
  | `00 10 00` | Tone mix table | `29` |
  | `00 20 00`, `22`, `24`, `26` | Tones 1–4 | `01 1A` each |
- **Common:**
  - name (12 ASCII bytes), category `0C`, level `0E`, pan `0F`;
  - coarse and fine tune `11`/`12`, octave `13`;
  - mono/poly `16`, legato `17`, portamento `19…1D`;
  - offsets (cutoff, resonance, attack, release, velocity) `22…26`;
  - bend up and down `29`/`2A`;
  - matrix controls from `2B`.
- **Tone mix table:** structure and booster `00…03`, then 9 bytes per tone from `05`: on/off, then key and velocity ranges.
- **Tone:**
  - level `00`, coarse and fine `01`/`02`, pan `04`, sends `0C…10`;
  - wave group type `27`, and wave group, wave L and wave R as four 4-bit groups each at `28`, `2C`, `30`;
  - pitch envelope `3A…47`;
  - filter: type `48` (0–6), cutoff `49`, resonance `4D`, envelope depth `4F`, envelope times and levels `55…5D`;
  - amp envelope: times `66…69`, levels `6A…6C`;
  - LFO 1 from `6D` and LFO 2 from `7B`, with the rate as two 4-bit groups;
  - step LFO from `01 09`.

**Checked:**
- **Reading part 1's patch** gave the sound playing, "Cmp'd Fng Bs" (category 12, level 90). It has 4 tones on:
  - waves 291, 294, 701, 148;
  - filter type 1, cutoff 40 / 40 / 50 / 50;
  - amp envelope attack 0, decay 40, sustain level 125.
- **Writing the four tones' cutoff** (110, then back) was audible as dull and bright, in an A/B every 3 seconds.
- **Writing the tone switches** to solo each tone in turn was audible: four different layers.
- Everything was restored from the values read first.
- **Key and velocity ranges (read, November 2026):** the four Combination sounds split inside the sound, through each layer's key range in the tone mix table. None uses fades.

  | Sound | Left hand | Right hand |
  |---|---|---|
  | Lounge Kit | up to F3: Ac.Bass B, Ride Cymbal | from F#3: Stage EP p C (velocity 1–121), Stage EP f B (122–127) |
  | 80s Combo | up to B3: MG Bass 1 B, Sine, White Noise | from C4: Juno Saw HD |
  | Analog Days | up to B3: JP-8 Square, Sine, White Noise | from C4: Trance Saw A |
  | Techno Craft | up to B3: Metal Vox W1, W2, W3 | from C4: Trance Saw B |

  Lounge Kit's electric piano also switches by velocity: a harder sample above 121. The full ranges run C-1 to G9 (MIDI 0–127), past the keyboard's 61 keys.
- **The app's Layers editor** (reading the patch, then writing waves, filter, envelopes, pitch envelope, LFOs and tone switches) works on the keyboard: checked by hand.
- **Playing response (listened to, 30 November 2026, on part 2, Pulstar Ld; everything restored after):**
  - **Matrix control works.** Common `2B + 9r` is route r's source, then 4 × (destination, sens ±63 as 1–127). A tone follows route r's destination m only if its Tone Control switch (tone `17 + 4r + m`) is 1 (ON).
    - Both sounds read (JupiterLead2, Pulstar Ld) use all four routes. None has source 1 (CC 1) or 0 (off).
    - **Route 1's source is 98,** and it carries the modulation: vibrato (PIT-LFO1) +10, in Pulstar Ld also LFO 1 rate +10.
    - **What 98 is:** a matrix source is OFF (0), CC 1–31 (1–31), CC 32–95 (32–95), Bend (96), Aftertouch (97), SYS CTRL 1–4 (98–101), Velocity (102), Key follow (103), Tempo (104), LFO 1 and 2 (105–106), and the pitch, filter and amp envelopes (107–109). So 98 is SYS CTRL 1. The JUNO-DS Parameter Guide (pp. 13 and 34) says the system controls are set per keyboard. This one's System Common `02 00 00 18`–`1B` read 1, 97, 2, 4: SYS CTRL 1 is CC 1 (the red pad), 2 aftertouch, 3 CC 2, 4 CC 4.
    - Sending CC 1 sweeps on the part's channel moved the vibrato (as is). With CUT +63 added to route 1's free destination and the layer's switch on, it also opened and closed the filter. **So source 98 is what CC 1, the red modulation pad, drives.**
    - Other routes' sources: 99, 100, 101 and 103 (not tested; going by the list in Roland's table, SYS2–4, velocity and the like).
  - **Cutoff key follow** (tone `4A`, 44–84 for −200…+200): +200 made C6 much brighter than C2, −200 darker.
  - **Velocity:**
    - cutoff velocity sens (tone `4C`) at +63: soft notes dark, hard notes bright;
    - level velocity sens (tone `62`) at +63: soft notes (velocity 20) all but silent, so a usable amount is well below the maximum.

### Checked against the JUNO-DS documents (5 December 2026)

The MIDI Implementation's whole address map and the Parameter Guide's Performance, Part, Effects and System pages, read against what the app writes. Probes: `tools/probes/system.py`.

- **No velocity range per part:** Performance Part `17`–`1A` are reserved. Velocity layers exist only inside a sound (the tone mix table).
- **Solo Part Select** (Performance Common `0C`: 0 off, n part n): **heard**, only the soloed part sounds. The app's lane headphones write it.
- **Chorus and Reverb Source** (Performance Common `33`, `34`: 0 the performance's, n part n's sound's): **heard** on Mystic Str, whose own reverb is SRV PLATE at 127 (the keyboard's: SRV HALL at 24) and own chorus DELAY at 127: the plate much bigger, and the sound's **delay echoed** (the performance chorus written as a delay never did). The performance's Chorus and Reverb Level (`04 01`, `06 01`) **do nothing** then: the sound's own level is used.
- **TMT Control Switch** (Patch Common `28`): every sound read had it 0. **Heard:** with layer 1 and 2 an octave apart, velocity layers off, ranges 1–63 and 64–127, and the red pad's route moving "Layer switch" (destination 28) at +63, the red pad switched layers only with `28` = 1. The app turns it on while a route moves "Layer switch".
- **System Common** (`02 00 00 xx`) read: Scale Tune Switch (`06`) **1**, so part temperaments aren't blocked; **Patch Remain** (`07`) **1**.
- **Patch Remain heard:** a chord held on part 1 (Mystic Str) **keeps sounding** when part 1 changes to Pop Organ 1, by bank select and program change and by writing the part's patch (`10 00 20 04`) alike; new notes play the new sound. The held notes' **effect changes** under them (the part's effect follows its new sound's own). Not tried: with the app's settings and layer edits written after the sound, and with a sustain pedal.
- **Not in the map, or not worth it here:** master EQ (only as a knob assignment), MIDI clock follow (Sync Mode isn't addressable), per-channel receive switches, velocity curve and phase lock (they shape incoming MIDI), voice reserve and patch priority, per-tone receive bender/hold/expression, redamper, wave tempo sync, release velocity. Different bend up and down (Patch Common `29`/`2A`, 0–48) exists; left out for now.
- **No Super Layer (7 December 2026):** the JUNO-DS map names no Super Layer, Split or Dual setting (split and dual are zones), and the GO:KEYS has no panel layering. A read of every Setup, Performance Common, MIDI, Part and Zone block (`tools/probes/layers.py`, read only) found no detune or pan spread, and reserved bytes the same on all 16 parts. A Super Layer would have to be built from layered parts' fine tune and pan.

## Setup (`01 00 00 xx`)

| Address | Setting | Result |
|---|---|---|
| `0D` | Chorus on/off | Used by the app |
| `0E` | Reverb on/off | **Checked by ear** (A/B test) |
| `12` | Transpose, −5 to +6, +64 | Works per GO:Plus; taken out of the app (the keyboard has its own) |
| `19` | "Arpeggio switch" | **Turns Loop Mix mode on** (checked). There's no arpeggiator. |
| `21` | Drum pattern switch | **Nothing audible** (checked); a JUNO-DS leftover |
| `29` | Chord memory switch | **Nothing audible** (checked): one key, one note |

## System (`02 00 xx xx`)

| Address | Setting | Notes |
|---|---|---|
| `02 00 00 05` | Master level | Scales the volume under the keyboard's own volume knob, so it can only turn it down. Taken out of the app. |
| `02 00 40 02` | Fixed velocity, 0 = play by touch | Taken out of the app |
| `02 00 40 03` | Touch curve, light/medium/heavy | Taken out of the app |

## What the keyboard sends (listened to, November 2026)

A listen-only script logged everything it sent over Bluetooth for a minute of playing, pressing the performance pads, and starting Loop Mix:
- **Notes go out on each sounding part's channel:** part n on channel n. A key in a layered range is sent once per part (a chord over four layered parts came out on channels 1 to 4, within about 15 ms); a key in only part 2's range, on channel 2 alone. So what's played can be told apart by part.
- **No MIDI clock,** ever, not even while Loop Mix plays. Loop Mix sends **Start** when it begins and **Stop** when it ends.
- **Loop Mix's parts are 8, 9 and 11–16:** choosing a set sends bank select (MSB 86–87, LSB 64–71) and a program change on each, and its patterns go out as notes (channels 11 and 12 heard). So Loop Mix rewrites those parts' sounds when it starts.
- **Performance pads:** the two modulation pads send CC 1 and pitch bend (which pad sends which is below). The other performance pads send only a reset (CC 1 = 0, bend centred), the same whatever the pad, or nothing: their effects stay inside the keyboard. **Those can't be told apart from each other over MIDI,** so none can serve as a start or stop button.
- **More sound settings (listened to, 30 November 2026, on part 2, Pulstar Ld; everything restored after):**
  - **Work:**
    - random pitch (tone `03`, index 13 = ±40 cents): repeated notes each slightly out of tune;
    - FXM (tone `35` on, `36` colour, `37` depth): grittier;
    - structure (mix table `00`): type 5 ring modulation, and type 3 with booster `01` +18 dB, both audibly different from type 1, with layers 1 and 2 on the same wave a fifth apart;
    - the step LFO (LFO wave 12, steps at tone `01 0A`–`01 19`, ±36 as 28–100): a stepped pattern;
    - LFO fade (tone `74` mode 0 "in", `75` time): vibrato swelling in.
  - **Analog feel** (common `15`, 127): heard, though subtle.
  - **More, one at a time, on part 1, JupiterLead2:**
    - **tone delay** (tone `09` Hold, time `0A`–`0B`): at 80 hard to tell, at 127 the note didn't start within 4 s, so the useful times are in between;
    - **wave pitch key follow** (`39`, 64 = 0): five rising notes at one pitch;
    - **alternate pan** (`07`, +63): notes left and right in turn;
    - **LFO key trigger** (`76`): a slow filter sweep restarting with each note;
    - **wave gain** (`34`, −6 against +12 dB): louder.

    The rest of the tone's envelope, velocity and key follow bytes are built the same way and taken on trust.
  - **Multi-byte values can't be read or written in part:** an RQ1 for the second byte of a wave number (tone `28`–`2B`) gets no answer. A DT1 of LFO 1's rate low byte alone (tone `6F`) was ignored, while both bytes (`6E`–`6F`) together were taken (checked). The app keeps and writes them whole: the delay time `0A`, the wave group and numbers `28`–`33`, the LFO rates `6E` and `7C`.
  - **Delay through the chorus: not heard.** The performance chorus (`10 00 04 00`) takes type 2 (Delay) and keeps it, but its 8 parameters (`04`–`23`, 4 nibbles of value + 32768 each) aren't reset with the type. The JUNO-DS Parameter Guide (p. 58) gives the Delay's parameters as Delay Left, Right and Center (0–1000 ms), Center Feedback (−98…+98 %), HF Damp, then Left, Right and Center Level. That is the layout the test used (300/450/600 ms, levels 127, the part's chorus send at 127), and no echo was heard. So the GO:KEYS likely doesn't run its chorus as a delay. **The reverb's DELAY works (heard):** with the setup's reverb switch on (`01 00 00 0E`), the performance reverb (`10 00 06 00`) set to type 1 (REVERB), level 127, and its parameters from `03` (4 nibbles of value + 32768 each) as 1 Type 6 (DELAY; 0–7 are ROOM1, ROOM2, STAGE1, STAGE2, HALL1, HALL2, DELAY, PAN-DELAY), 2 Time 90, 4 Delay Feedback 90. With part 1's reverb send (`10 00 20 1E`) at 127, short notes echoed. The reverb switch was off on this keyboard, and its reverb was type 3 (SRV HALL). Note that a part's chorus send (`10 00 2n 1D`) was 0 by default.
  - **Structure types,** from the JUNO-DS Parameter Guide (pp. 6–7), for tones 1 & 2 (and 3 & 4):
    1. separate;
    2. the two filters stacked;
    3. mixed, filtered, then boosted;
    4. boosted, then the two filters;
    5. ring-modulated, then the two filters;
    6. ring-modulated with tone 2 mixed in, the filters stacked;
    7. tone 1 filtered, then ring-modulated with tone 2;
    8. both filtered through the ring modulator, tone 2 mixed in, then filtered;
    9. each filtered, then ring-modulated;
    10. as 9, with tone 2 mixed in.

    Tone 1's level sets the balance (and the booster's or ring's depth). If one tone of the pair doesn't sound (off, or out of its key or velocity range), the other plays as type 1.
- **SysEx sent too fast is lost (checked, 30 November 2026, over Bluetooth).** A burst of DT1s rewriting parts 1–4's settings unchanged, then a marker (part 4's pan) at the end:
  - with no gaps, 2.6 KB arrived whole, but at 7.8 KB and 15.5 KB the marker was lost;
  - in batches of up to 256 bytes 20 ms apart (as Roland's own keyboards send), it was still lost;
  - **one message every 10 ms lost nothing, even at 15.5 KB.**

  The app queues each keyboard's messages and sends one every 10 ms (crux-midi's `Connections::send`, paced with crux_time timers; the shell only transmits). A reconnect with four parts is about 1.6 KB, in 105 messages.
- **The chorus (read and listened to, 30 November 2026):**
  - The setup's chorus switch was on, and the performance chorus was type 3 (GM2 CHORUS) at level 127.
  - Its parameters from `04` (4 nibbles each, value + 32768) read 0, 64, 8, 80, 3, 19, 0.
  - **Corrected:** that is Roland's GS/GM2 chorus order and its defaults: pre-LPF 0, level 64, feedback 8, **pre-delay 80, rate 3, depth 19**, send to reverb 0. The Parameter Guide's list (p. 58) leaves out the pre-delay.
  - The first reading (no pre-delay) took rate 3 for depth. The "depth 127" test actually set the rate to 127, a fast warble, which is why it was so clearly heard. Before the fix, the app's Rate and Depth knobs wrote the pre-delay and the rate.
  - The parts' chorus sends (`10 00 2n 1D`) were 0, except where set.
  - **The JUNO-DS's own CHORUS (type 1) works, and is much clearer** (heard twice, on part 2 with its send at 127): level 127, parameters from `04` filter off (0), cutoff 8, pre-delay 20, rate 10, depth 127, phase 90, feedback 0 (the Parameter Guide's order, p. 58).
    - Unknown: the value scales of pre-delay (0.0–100.0 ms) and rate (0.05–10.00 Hz, or note). Its 4th parameter at 2 against 100 made no clear difference, so it may not be the rate, or its scale is different.
    - Raising GM2 CHORUS's own level (its 2nd parameter) from 64 to 127 made no clear difference.
- **Tempo (read, 30 November 2026):**
  - The note values that a rate or delay past 127 takes (1/64T … 2/1) follow the keyboard's tempo. On the JUNO-DS that's the performance's ("Recommended Tempo", Performance Controller `10 00 60 54`–`55`, two 4-bit bytes, 20–250). This GO:KEYS read 120.
  - Untested: writing it, whether Loop Mix uses the same tempo, and whether the GO:KEYS follows incoming MIDI clock (the JUNO-DS does as a "slave").
  - **Synced rates follow the panel tempo, not this one (checked by ear, 15 December 2026):** a layer LFO set to a note value (Dubstep Wobble) slowed and quickened with the GO:KEYS's tempo buttons, while writing the performance tempo (the app's Tempo, the P-6's tempo followed) changed nothing heard. The performance tempo read back as written (137).
  - **The panel tempo is `01 00 01 08`–`09` under model `00 00 00 28`** (read, 15 December 2026), two 7-bit bytes, high then low (`00 62` = 98); three presses of tempo up read `00 65` (101). Under model `3C` the address doesn't answer. **Writing it is ignored** (15 December 2026: `01 00 01 08` = `01 0C`, 140, under model `28` read back 101 and nothing was heard).
  - **The tempo buttons can be pressed over MIDI** (heard, 16 December 2026), as GO:Plus's `loopmix_tempo` does: under model `00 00 00 28`, `01 00 05 04` = `00` is tempo up and `01 00 05 03` = `00` tempo down, a bpm each. 40 presses up, 40 ms apart, read back 60 then 100, the display followed, and Dubstep Wobble's synced rate sped up for fresh notes; 40 down put both back at 60. So a tempo is set by reading `01 00 01 08` and pressing the difference: the app does so whenever its Tempo is set (D-71, `shared/src/app/tempo.rs`), the two buttons the only writes invariant 16 allows under model `28`.
  - **An effect's note values play at a fixed 120** (heard, 16 December 2026), whatever either tempo says. Detuned Piano Stab's Effect 1 Delay at 1/4, feedback about +60 %: the same at 70 and at 170, with the panel tempo and the performance tempo both set and the effect's whole block rewritten after them (`10 00 02 00`, type first). The note value does count: flipping 1/4 and 1/32 every 4 s was heard; 1/4 and 500 ms (a quarter at 120) sounded the same, 1/4 and 353 ms (at 170) didn't. A note-mode time ignores its own ms field (40 and 500 alike). Where 120 comes from is unknown: no other tempo is known in the map. So the app writes a note value as its ms or Hz at its own Tempo, the switch off, and writes those again when the Tempo moves (D-72).
  - **Incoming MIDI clock is ignored** (heard, 15 December 2026): 8 s of clock at 140 bpm (448 ticks, no Start) left a synced wobble at the panel's 101. Nor with Start (heard, 16 December 2026): 24 ticks, Start, 15 s of clock at 60 bpm, then at 180, then Stop, fresh notes played all along (a synced rate is set as a note starts), left Dubstep Wobble's quarter-note wobble at the panel's 97, and Loop Mix didn't start; the tempo buttons, down to 60, slowed it at once. So nothing the app sends is known to move a synced rate: only the tempo buttons do.
- **The two modulation pads (listened to, 30 November 2026),** red and silver, unlabelled. Both send smoothly changing values on every playing part's channel, not just on and off:
  - **Red:** bends the pitch like the silver pad (both ways from its middle, by hand, 1 December 2026) and sends CC 1 (modulation) on top. Sliding left or right changes only the bend. **The modulation builds up while the strip is held, wherever it's touched** (checked by hand with a Pan target, 1 December 2026: the same rise to the right from any position; the log saw CC 1 climb smoothly to 100). So a route's amount sets how far its target goes once built up, and its sign the direction; the finger can't steer it. CC 1 is what a sound's modulation route (source 98) follows, and what the app's Modulation settings set.
  - **Silver:** pitch bend both ways from its middle: right bends up, left bends down (checked by hand, 1 December 2026; the logging run only went one way). How far is the part's Bend range. CC 1 stays at 0.

- **Parts 9–12 play notes sent on channels 9–12 (checked):** a C–E–G sent on each, with nothing written first, sounded as four instruments (an electric guitar, a drum kit, another guitar, a piano-like sound: what Loop Mix left there). Their zones were off and parts 11 and 12's key range was 0–0, so **neither the zone switch nor its key range filters notes from MIDI:** they only decide what the keys play.
- **Part offsets `00` and `01` are the receive channel (0–15) and the receive switch,** as on the JUNO-DS: parts 9–12 read 8–11 and 1.

## The performance pads and Func

Two rows of five pads, each row one strip to slide along: red above, silver below. The [Func] button changes what both do, and stays on until it's pressed again (its icon lit in the display). Roland's names for the four jobs are in the GO:KEYS Owner's Manual, p. 2.

| | Func off | Func on |
|---|---|---|
| Red (upper) | "Vary the pitch or apply vibrato, etc.": pitch bend, and CC 1 building up while held | "Filter effect": MFX3's switch and its third parameter |
| Silver (lower) | "Pitch change": pitch bend | "Roll effect": not yet looked at |

### Func off: messages

The pads send CC 1 and bend on the channel of every part the keys play. They leave the effects' settings alone (`mfx.py pads`, 3 December 2026). What the messages do is up to whatever listens:

- Bend moves each part's pitch, as far as its Bend range (Part `0D`).
- CC 1 drives the sound's modulation route (source 98 or 1), usually vibrato, on the layers that follow it.
- CC 1 and bend also move a setting of MFX1, 2 or 3 if one of its four controls has that source and its control channel is a part's the pads send on.

All of these happen at once: a red pad given an effect control still plays the sound's vibrato and bends the pitch.

### Func on: MFX3, with no message

- **The filter is MFX3's own content.** Before the app writes to it, MFX3 holds a SUPER FILTER with its switch off: high-pass, −36 dB, cutoff 60, resonance 20 (read, 3 December 2026). Func with the red pad switches MFX3 on (Setup `0C`) and writes its third parameter, which for this type is the cutoff. So with no Effect 3 picked in the app, a filter sweep is still heard.
- **The pad doesn't write a type.** With MFX3 set to PHASER it stayed PHASER (read, 3 December 2026). With another type there, the pad switches that type and writes *its* third parameter: slot 2 in the tables above.

| Third parameter | Types |
|---|---|
| Cutoff | Super filter, Lo-fi noise, Lo-fi radio |
| Rate in Hz | Tremolo, Auto pan, Hexa-chorus, Space-D, Chorus → delay |
| The rate's or time's Hz/note or ms/note switch, or its note | Phaser (switch), Delay, Mod delay, Long delay and the other delays that start with a time (note) |
| Step 3 | Slicer, Step filter, Step pan, Step ring mod, Step pitch shifter |
| A switch or a short list | VS overdrive and VS distortion (amp on), Low boost (width), Phonograph (disc type), Lo-fi compress (post filter), Ring mod (polarity), Humanizer (vowel 1), Limiter (ratio) |
| Something else | Rotary (woofer fast), Tape echo (intensity), Auto wah (peak), Room & hall (time), Overdrive and Distortion (low gain), Chorus and Flanger (pre-delay) … |

- **The keyboard says nothing about it.** The switch and parameter can be read (RQ1), not listened for.
- **Not known yet:** whether a touch toggles MFX3 or holds it on; whether the third parameter follows the finger, and over what range; what a value outside a type's range does; what Roll does, and to which parts.

### What the app writes to MFX3

- **Effect 3 with a type:** the switch on, then the type, its 32 parameters, sends and controls. It plays all the time, on every part, whether Func is on or off. Func with the red pad can then switch it off.
- **Any change to Effect 3 in the app:** the whole of it again, the switch included. Turning one knob switches it back on after a pad switched it off, and puts the third parameter back to the app's value. (From the code, `effect_unit`.)
- **Effect 3 off:** the switch only. The type and settings already in MFX3 stay, so once the app has set a type, Func with the red pad brings back that type; the keyboard's own filter returns when the keyboard is switched off and on. (From the code, `go_keys::effect`; not yet heard.)
- **Effect 3 never set since launch:** nothing on connecting. Recalling a preset writes it either way.

## Loop Mix (from GO:Plus, not used)

GO:Plus drives Loop Mix with NRPNs on channel 16:
- style (22);
- a pattern per part (5 parts × 11 variations);
- stop a part, or all of them;
- key (12);
- tempo, read at `01 00 01 08` and stepped up or down through model `00 00 00 28`.

Leaving Loop Mix writes `01 00 00 19` = 0. Not used by the app.

## The sound list

- **Source:** GO:Plus's `GO-sounds.md`, turned into `catalogue/data/patches.tsv` by `tools/import-sounds`.
- **Two corrections:** GO:Plus lists **Clavi Bass** (121·3) and **Hammer** (121·4) at program 40, but in GM2 they're variations of Synth Bass 1, program 39. At 40, Clavi Bass played Attack Pulse. The import tool corrects both, and a test checks that no two sounds share an address.
- **"GO Grand"** (MSB 0) is left out: no bank on the GO:KEYS has MSB 0.

## How the findings were made

These are throwaway Python scripts using `python-rtmidi` and GO:Plus's functions:
- read blocks with RQ1 and print them;
- write one value, read it back, and put the original back;
- for checks by ear, script the change while someone plays. Examples are a top-key-to-advance stepper, a 3-second A/B toggle, and a script that swaps zones one second after the first note.

Every experiment restored the values it found; switching the keyboard off and on resets the temporary performance too.
