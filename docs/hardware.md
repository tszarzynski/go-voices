# What we found about the GO:KEYS

Roland documents only a little of what the GO:KEYS accepts over MIDI. Almost everything Go:Voices does rests on things we tried on a real keyboard first. This page sums up what we learned, what was confirmed and how. The byte-level details, with every address and value, are in [The GO:KEYS over MIDI](go-keys-midi.md).

## The keyboard we tested

- **Model:** GO:KEYS (GO-61K), firmware 1.21.
- **Connection:** Bluetooth MIDI from a Mac (the port is called `GO:KEYS MIDI Bluetooth`).
- **When:** November and December 2026.

Other GO:KEYS models (the GO:KEYS 3 and 5) are different instruments and weren't tested.

## How we checked things

We used four kinds of check, and every finding says which one it rests on.

| Check | What it means |
|---|---|
| **Read** | We asked the keyboard for a value with Roland's read request (RQ1) and it answered. Used to learn power-on values, a sound's layers and waves, and every drum kit. |
| **Read back** | We wrote a value, read it back to see the keyboard kept it, then put the original back. |
| **Heard** | Someone played the keyboard while a script changed one thing, and said what they heard. Most were A/B tests that switched every 3 seconds, or changed once at 10 seconds into a 20-second run. For the hardest cases, the listener didn't know which setting was playing. |
| **Listened to** | A listen-only script logged everything the keyboard sent while someone played, pressed the pads and started Loop Mix. |

The scripts are in `tools/probes/` (`mfx.py`, `drums.py`, `sounds.py`, `system.py`). They use `python-rtmidi` and [GO:Plus](https://github.com/waldt/goplus)'s functions, and every one puts back the values it found. Switching the keyboard off and on resets everything they touch too.

On the app's side, unit tests compare every message the app builds with GO:Plus's own functions, and write factory effect settings read from the keyboard back slot for slot.

## The big findings

### The GO:KEYS is a JUNO-DS inside

The keyboard takes the JUNO-DS's whole patch map: each part's sound can be read and rewritten layer by layer, at the addresses in Roland's [JUNO-DS MIDI Implementation](https://static.roland.com/assets/media/pdf/JUNO-DS_MIDI_Imple_eng02_W.pdf). [GO Tone Bridge](https://github.com/madbadware/go-tone-bridge) found this first.

- **Read:** part 1's patch gave the sound playing, with its four layers, waves, filters and envelopes.
- **Heard:** writing the layers' cutoff (dull, then bright), switching single layers on, and the Layers Editor's waves, filter, envelopes, pitch envelope, LFOs, step LFO, FXM, ring modulation and booster, velocity and key follow, random and alternating pan, and layer delay.
- **Heard:** the JUNO-DS's three multi-effects, its chorus and reverb, and how effects chain (a part sent to Effect 2 skips Effect 1).

This is what makes the Layers Editor, the Drum Kit Editor and the Effects window possible.

### What's playing is a 16-part performance

The keyboard plays a JUNO-DS-style performance. Each part has a sound, a zone (whether the keys play it, which keys, the octave) and settings.

- **Heard:** split and layer, with two zones over different or the same keys.
- **Heard:** every Part tab setting the app offers. Picking a new sound doesn't reset them.
- **Read:** the power-on values. Some differ from GO:Plus: glide is off, not the sound's own, and parts 1–4 start with reverb sends of 50, 60, 75 and 75.
- **Heard:** with no zone 1–4 switched on, the keys play part 1 anyway.
- **Checked:** parts 9–12 play notes sent on channels 9–12 even with their zones off. A zone only decides what the keys play.

### Messages sent too fast are lost

Over Bluetooth, a burst of SysEx loses messages, even in 256-byte batches 20 ms apart, as Roland's own keyboards send. **One message every 10 ms lost nothing, even at 15.5 KB** (checked with a marker at the end of the burst). The app sends each keyboard one message every 10 ms.

Values that span more than one byte, like a wave number or an LFO rate, must be read and written whole: a write of half of one is ignored (checked).

### Held notes can keep their sound

The keyboard's **Patch Remain** setting lets a held chord keep sounding when its part changes sound; new notes play the new sound (heard). The app switches it on when it connects. Not tried with a sustain pedal.

### A sound's layers decide what reaches the chorus

A part's chorus send only scales what the sound's layers send. JUNO Piano 1's layers send nothing to the chorus, so turning the part's chorus send all the way up gave no chorus at all, in five runs. With the layers' sends opened, the chorus was heard at once.

### The pads

- **Red pad:** bends pitch, and sends CC 1 (modulation), which builds up while you hold it wherever you touch, and falls back to 0 within half a second of letting go (listened to, then checked by hand). CC 1 is what a sound's modulation routes follow.
- **Silver pad:** pitch bend, right up and left down (checked by hand).
- **The other performance pads** send only a reset, or nothing, so the app can't tell them apart.
- **Func on:** Roland's manual calls the red row Filter and the silver row Roll. The red pads switch the multi-effect the app calls Effect 3 on and off and change its third setting, without sending anything. Until the app sets a type there, it holds a high-pass filter and that setting is its cutoff, so a filter sweep is heard with Effect 3 off in the app. Roll hasn't been looked at. Details: [The performance pads and Func](go-keys-midi.md#the-performance-pads-and-func).

### Drum kits

- **Heard:** a kit is picked by bank select and program change. Writing the bank to the part loads the kit's data, but the part goes on playing its old sound.
- **Read:** every kit's keys and waves, by trying every bank and program (`drums.py`).
- **Heard:** the keys of some JUNO-DS kits use waves the GO:KEYS doesn't have, and are silent. The 909 Kit is missing nearly everything; the 808 Kit's kicks, snares and hats; EDM Kit 1 and Drum&Bs Kit a few hits. Writing a wave the keyboard does have to a silent key brought it back, which is how the app's whole and rebuilt kit presets were made.
- **Heard:** a key's wave, amp envelope and the Part tab's cutoff, decay, attack, release, tuning and octave on a whole kit.

### Sounds and waves

- **Read:** every sound's layers and waves, by picking each in turn on a part nobody plays (`sounds.py`, about 13 minutes). This is what tags, wave search and More Like This are built on.
- **Found:** the JUNO-DS's six "Sampled" sounds (87·72·059–064) use only waves the GO:KEYS lacks, so they're silent, and the app leaves them out. Their waves (2403–2413) are in the same built-in wave group as every other sound's (group type 0, group 1); the highest any working sound uses is 861. So they point at recordings only the JUNO-DS has, not at user or expansion memory. No way to add waves was found: the GO-61K has no wave expansions or sample import, and the MIDI map writes settings, never audio.

### Corrections to the sound list

GO:Plus lists **Clavi Bass** (121·3) and **Hammer** (121·4) at program 40; on the keyboard they're at 39, and at 40 Clavi Bass played a different sound (heard). The import corrects both. **GO Grand** (MSB 0) is left out: no bank on the GO:KEYS has MSB 0.

## What didn't work, or isn't there

- **The chorus as a delay:** the performance chorus takes the Delay type, but no echo was heard. The reverb's Delay works.
- **Some Setup switches do nothing:** the drum pattern and chord memory switches are JUNO-DS leftovers. The "arpeggio" switch turns on Loop Mix; there's no arpeggiator.
- **No velocity range per part:** velocity layers exist only inside a sound.
- **No MIDI clock** is ever sent, even while Loop Mix plays; Loop Mix sends only Start and Stop.
- **No stepped glide:** the JUNO-DS's portamento only slides.
- **The keyboard's MIDI output doesn't show which parts sound:** notes go out on channel 1 even after zone 1 is switched off.

## Not verified yet

- Patch Remain and the part's sound change with a sustain pedal held.
- 15 of the 16 ways the multi-effects can be connected (only the two the app uses were heard).
- Effect 2's controls by ear (Effect 1's and Effect 3's were heard).
- Writing the tempo, and whether the keyboard follows incoming MIDI clock.
- A bend range of "the sound's own" by ear.
- Of the 56 effect types the app writes, 41 were checked against a factory sound read from the keyboard. The other 15 rest on Roland's guide: six are used by no factory sound, and the nine added since 1.2.0 haven't been compared with one. All 15 were checked by ear.

Found something different on your keyboard? [Open an issue](https://github.com/tszarzynski/go-voices/issues) with your model and firmware version.
