# Multi-effects (MFX)

> **History.** Done and released (0.7.0, 4 Dec 2026). Its "Later" ideas that are still open are in [status.md](../status.md).

## Outcome
From Go:Voices, a person picks the GO:KEYS's multi-effects and sets their settings:
- two effects, Effect 1 and Effect 2, that each part chooses between;
- one Keyboard effect after them, for the whole keyboard.

Each effect plays its sound's own effect, or a type the person picks from a first set of about 12, with that type's own settings.

## Acceptance checks
- A part set to Effect 1 with a picked type is heard through it, and set to None it isn't — manual `#mfx-heard`
- Each of the first types' settings changes the sound as its name says — manual `#mfx-types`
- A type and its settings are written as the keyboard read them back: every parameter slot, the Hz/note rates, the 0–30 gains — unit: go_keys tests `#mfx-bytes`
- An effect set to Sound's plays its sound's own effect, and still does after a new sound — manual `#mfx-sounds-own`
- Seamless switching to a new sound keeps the part's effect, with no gap in the effect — manual `#mfx-seamless`
- Presets save and recall the effects; a reconnect writes them again — unit: app tests `#mfx-presets`
- `just` (fmt, pedantic clippy, tests) passes — unit `#mfx-checks`

## What the keyboard does (read and heard, 3 December 2026)
See docs/go-keys-midi.md, "Multi-effects", and `tools/probes/mfx.py`.
- **Three units:** MFX1 at `10 00 02 00`, MFX2 at `08 00`, MFX3 at `0A 00`, each `91` bytes:
  - type `00` (0 THRU … 80);
  - output and sends `01…04`;
  - four controls `05…10`;
  - 32 parameters from `11`, 4 nibbles each, value + 32768.
- **Per part:** Output Assign `1F` (0 MFX, 1 direct) and Output MFX Select `20` (MFX1–3).
- **Per unit:** Source at `10 00 00 30–32`, 0 for the performance's own settings or n for part n's sound's own MFX.
- **Structure TYPE08** (`10 00 00 37` = 7): MFX3 comes after MFX1, and likely after MFX2 too.
- **Parameters** follow the Parameter Guide's list in order (pp. 40–57). Two things it doesn't show:
  - a rate that can be a note value takes 3 slots: Hz/note switch, Hz, note;
  - ±15 dB gains are written as 0–30.
- Slots past a type's list hold leftovers from earlier types.

## Approach
**Core (shared/).**
- **A new `mfx` module: one table of the first types.** Each type has its Roland number and name, and for each setting:
  - its label and slot;
  - its range, encoding and default;
  - its choices or note values.
  - Its full parameter list is always written whole, so no leftovers.
  - Defaults come from factory sounds that use the type (read with the probe), not guesses.
- **Settings.** Three effect units (Effect 1, Effect 2, Keyboard effect). Each has:
  - a Type: Sound's, or one of the first types;
  - the type's own settings, as many as its table lists (Slicer has 23, with its 16 steps).
  - They're keyboard-wide like the reverb: written together with their type, as `Target::Reverb` is (`Target::Effect(unit)`).
  - Each part gets an Effect choice: Effect 1, Effect 2, or None.
    - None sends the part to the Keyboard effect only, so it never skips it.
    - The setting is written as Output Assign 0 with Output MFX Select.
- **Sound's.** The unit's Source is the first part, lowest first, that uses it; with no part, it's THRU. Picking a type sets Source 0 and writes the block.
- **Seamless switching.** A part's spare (n + 4) gets the same Effect choice when its sound is written. If the unit's Source is the old part, it moves to the spare at the switch.
- **Connect, presets, Reset.** Every write path the reverb and chorus use:
  - written on connect only once changed;
  - kept in presets;
  - put back to the keyboard's own by Reset: the sound's own on Effect 1 and 2, the keyboard effect off.

**Shell (apple/).**
- **Keyboard sheet:** three cards, Effect 1, Effect 2 and Keyboard effect, beside Reverb and Chorus. Each shows its Type, then the type's own settings, labelled from the table.
- **Part editor:** the Effect choice in the Effect sends group, next to the reverb and chorus sends.
- The UI stays generic: settings come from the core with their labels and ranges. No per-type views.

## Decisions
- Units 1 and 2 are shared, and each part picks one (the person chose "Pick a unit per part", 3 Dec 2026).
  - Unit 3 is the Keyboard effect, after the others in the keyboard's structure (TYPE08 kept, not exposed).
- Each type's layout: the Parameter Guide's order, with the slots and value scales of Roland's INTEGRA-7 Editor maps (via sigma/integral's `mfx_params.rs`, MIT) where the two synths share a type. Checked: they agree for Chorus, Flanger, Phaser, Tremolo, Auto pan, Rotary, Delay and Slicer.
  - They differ for Overdrive and Distortion: the JUNO-DS's have no Tone or Amp switch, as SH Sqr Lead's read showed.
  - Super filter (read on the keyboard) and Tape echo (from the guide alone) aren't on the INTEGRA-7.
  - A rate or time that can be a note value is one setting: Hz (1–200) or ms (0–1300), then the note values past them, as the app's LFO rates do.
- Start with about 12 types, adding more later. The person agreed to "about 12 first" on 3 Dec 2026. Proposed set:
  - SUPER FILTER, PHASER, FLANGER, CHORUS, TREMOLO, AUTO PAN, SLICER, ROTARY;
  - OVERDRIVE, DISTORTION, DELAY, TAPE ECHO.
- None goes to the Keyboard effect rather than Output Assign A, so the Keyboard effect applies to every part.
- Reset and a clean slate write Effect 1 and 2 as the sound's own and the keyboard effect off, as a GO:KEYS has them at power-on: no read of the keyboard's own needed.
- The Effect choice sits after the reverb and chorus sends in its card, keeping the card as it was.
- Not now:
  - the MFX controls (red pad, SYS CTRL 1, driving an effect setting);
  - the other 15 structures;
  - the sends from an MFX to the chorus and reverb.
- Tracked in Blume (the person: "Yes, track it").
- Risk, to check with the keyboard: MFX3 is switched off normally (Setup `0C` = 0), and its SUPER FILTER may be the performance pads' effect. If the pads use MFX3, the Keyboard effect may need to give way while a pad is held, or move to a unit the pads leave alone.
  - Found on the keyboard (3 Dec 2026, `pads` probe): the pads alone (red and silver) send only pitch bend and CC1 on channels 1–4 and leave the effects alone. With Func held, the red pads drive MFX3: each press switches it on or off (Setup `0C`) and writes its third parameter (bytes `1B`–`1C`: 80, 127, 50 …). They keep the type that's set (Phaser stayed Phaser), so the third slot is Rate for Auto pan and something else for other types. The keyboard sends nothing when this happens: the app can't see it.
- One Effects sheet for every effect: the person asked for "all effect related ui elements in a separate space with the flow explained" and chose a sheet opened from the toolbar (3 Dec 2026), drawn like the Layers blocks.
  - Parts → Effect 1 or 2 (or straight on) → Keyboard effect → out, with Chorus and Reverb beside; a line from each part to its effect.
  - Click a part or a block: its settings below. The part's Effect and sends leave the Part tab for one line that opens the sheet; the Keyboard sheet keeps Tempo.
  - Where the chorus and reverb take their sound from (the part's sends, or each MFX's own `02`/`03`) is drawn provisionally until checked on the keyboard.
- On the Mac, Effects is its own window (play and pick sounds while it's open), and the keyboard settings stay a sheet (3 Dec 2026): a popover's arrow keeps the system's see-through material, which didn't sit with the app's panels, and the person chose the sheet over a window. iPhone and iPad keep sheets.
- Build what doesn't need the keyboard first, while it's not at hand (the person, 3 Dec 2026). The scan and the checks by ear wait for it, and the defaults stay provisional until the scan.

## Tasks
### Plan
- [x] Find the MFX on the GO:KEYS: read, A/B by ear, the probe script `#mfx-probe`
- [x] Correct the docs: "no MFX" was wrong `#mfx-docs`
- [x] Choose how parts share units, and the first types `#mfx-decide`
### Build
- [x] The first types' tables `#mfx-tables`
  - [x] Each type's settings from the Parameter Guide, laid out by the rules the reads showed (defaults provisional until the scan) `#mfx-type-lists`
  - [x] `mfx` module: the table, encoding (rates, gains, nibbles), unit tests on the bytes `#mfx-module`
  - [x] Probe, waiting for the keyboard: read the MFX of every catalogue sound on a spare part, to confirm each type's slots and take real defaults `#mfx-scan`
    - Read on the keyboard (3 Dec 2026, 1,383 sounds, 2 partial): 160 use one of the app's 12 types, and every one fits the app's slots. Each rate or time that can be a note has its switch in the slot before it and its note after (Phaser 2–4, Super filter 7–9, Slicer 16–18, Delay 0–2 and 3–5), as the app writes them; Tape echo's one sound (Space Echo) fills Heads to Level in the app's order. The app's defaults stay (the Parameter Guide's); the factory sounds set some higher (Phaser depth 64, Distortion level 70). Most-used types the app doesn't offer: Equalizer 477, Thru 234, 3D delay 54, Hexa-chorus 52, Enhancer 45, Compressor 40, Low boost 37, 3-tap pan delay 34, Mod delay 31.
- [x] Core settings `#mfx-core`
  - [x] Effect units' Type and settings, written together with `Target::Effect(unit)` `#mfx-unit-settings`
  - [x] The part's Effect choice (Effect 1, Effect 2, None), written as Output MFX Select (Output Assign is already MFX on every part) `#mfx-part-choice`
  - [x] Sound's: the unit's Source follows the first part that uses it `#mfx-source`
  - [x] Seamless switching: the spare gets the part's choice, and the Source moves with it `#mfx-spares`
  - [x] Connect, presets, Reset: written once changed, kept, and put back to the keyboard's own `#mfx-persist`
  - [x] View model: cards and the part's choice, settings shown by type `#mfx-view`
- [x] Mac app `#mfx-shell`
  - [x] Keyboard sheet: Effect 1, Effect 2 and Keyboard effect cards (drawn by the existing cards; builds) `#mfx-sheet`
  - [x] Part editor: the Effect choice in Effect sends `#mfx-part-ui`
  - [x] Help text and wording `#mfx-help`
- [x] Effects sheet `#fx-sheet`
  - [x] Core: `ShowEffects`, `ShowEffectBlock`, the sheet's view (parts, units, chorus and reverb, the picked one's settings) `#fx-core`
  - [x] Part tab: the Effect choice and sends out, a summary line in; Keyboard sheet: Tempo only `#fx-move`
  - [x] Mac app: the sheet, its flow diagram in the Layers blocks' style, a toolbar button `#fx-shell`
  - [x] Help and wording `#fx-help`
- [x] Update docs/go-keys-midi.md with each type's slots as checked, and what the probes found since (switches, pads, sends, the scan) `#mfx-docs-types`
- [x] README: the Effects window `#mfx-readme`
- [x] The Effects window's settings rearranged (4 Dec 2026, from the person's screenshots; "lovely"): the type in one line, label beside its menu; cards in two equal columns, a card in both when its settings don't fit in one, a lone card joined by the next that fits (never the output, which stays last); a row's cards as tall as each other, and a card of choices alone as tall as one with knobs; labels without what their card's title says; two choices other than off and on both shown; an effect's steps across the card, what they do beside them `#mfx-layout`
- [x] Code review of the branch (4 Dec 2026; the person: "yes fix and do as suggested"): a part keeps its effect when parts are removed or added (the default follows a part's place, so a moved or copied part keeps its own as a change); an added part, a reset with the sound's own settings and seamless switching write the effects' sources, before the keys; Compare leaves the part's effect as it is; the effects' sends have tooltips; tried on the keyboard (the person: "removing part keeps correct effects, compare leaves effects", 4 Dec 2026) `#mfx-review-fixes`
- [x] Layers: the velocity curves (Fixed, 1–7) drawn in their menu, white, with names (Linear … Reverse S), the name shown when closed (the person: "let's do velocity curves only. i like the pictures idea", then "beautiful", 4 Dec 2026) `#velocity-curves`
- [x] README screenshot: the main window again, and the Effects window (the person's, 4 Dec 2026) `#mfx-screenshot`
- [x] Commit on a feature branch (`mfx`) `#mfx-commit`
### Test
- [x] The device tests written up, with probes for the pads, the sends and the scan: [mfx-device-tests.md](mfx-device-tests.md) `#mfx-device-prep`
- [x] `just` passes; unit tests on the bytes, presets and spares `#mfx-unit-tests`
- [x] Look at the Effects sheet in the running app: the flow, picking blocks, the part line `#mfx-ui-look`
- [x] Seven more types, the factory sounds' most used: Equalizer, Low boost, Enhancer, Compressor, Hexa-chorus, Mod delay, 3-tap delay (the person: "add more effects", 3 Dec 2026). Layouts from the INTEGRA-7 maps matched by name (its numbers differ), each checked against a factory sound written back as read; added at the end of the list, as presets keep a type by its place. 3D delay left out: not in those maps `#mfx-more-types`
- [x] 3D delay, from the JUNO-DS Parameter Guide (p. 52; the person: "do a 3d delay. you have access to documentation", 4 Dec 2026): the 3-tap delay's settings with an output mode before its EQ, checked against Himalaya Ice written back as read `#mfx-3d-delay`
- [x] Six more types from the Parameter Guide (pp. 41–55): Auto wah, Space-D, Guitar amp, Lo-fi compress, Pitch shifter, and Room & hall (an effect's own reverb, apart from the shared one); each checked against factory sounds written back as read (the person: "yes all", 4 Dec 2026) `#mfx-six-more`
- [x] The rest of the guide's filters (pp. 41–43): Spectrum, Isolator, Step filter (its steps as bars, as the slicer's), Humanizer and Speaker simulator; each checked against a factory sound written back as read (the person: "add all of them", 4 Dec 2026) `#mfx-filters`
- [x] By ear on the keyboard: the five added filters, each heard as named with its main setting changed; the step filter's four filter types in Super filter's order (4 Dec 2026, the person: "fine" for each) `#mfx-filters-heard`
- [x] 16 more types (the person: "add the suggested ones and the ones from the table", 4 Dec 2026): the most used left (3D chorus, Sympathetic reso, Limiter, VK rotary, VS distortion and overdrive, Pitch shifter, Reverse and Analog delay, Infinite phaser), each checked against a factory sound written back as read; and, from the guide alone (no factory sound uses them), for ambient and house: Long and Analog long delay, Shuffle delay, Step pan, Chorus → delay, Lo-fi noise. The 2-voice shifter is renamed so the one-voice one is Pitch shifter `#mfx-sixteen-more`
- [x] Step pan's steps as bars either way from the middle; each pattern card says what its steps do `#mfx-step-pan-bars`
- [x] By ear on the keyboard: the 16 added types, the guide-only six first, each heard as named with its main setting changed (4 Dec 2026, the person: "fine" for each) `#mfx-sixteen-more-heard`
- [x] The seven types first taken from the INTEGRA-7's lists (Equalizer, Low boost, Enhancer, Compressor, Hexa-chorus, Mod delay, 3-tap delay) checked against the JUNO-DS Parameter Guide: each matches, setting for setting (4 Dec 2026) `#mfx-integra-checked`
- [x] The type menu in groups (Filter, Tone & dynamics, Modulation, Drive & amp, Delay & reverb, Pitch) under headings; each type keeps its value, as presets hold it `#mfx-type-groups`
- [x] The slicer's 16 steps as bars to draw, as the step LFO's, rising from the bottom (the person: "Slicer pattern editor could use same ui as step wave editor in layers?", 4 Dec 2026) `#mfx-slicer-bars`
- [x] By ear on the keyboard: the grouped menu, the slicer's bars, and the six added types, each heard as named with its main setting changed (4 Dec 2026, the person: "fine" for each) `#mfx-six-more-heard`
- [x] By ear on the keyboard: 3D delay, its three taps, feedback, tap levels and output mode (4 Dec 2026, the person: "fine") `#mfx-3d-delay-heard`
- [x] By ear on the keyboard: the seven added types; Equalizer's Q above all (88 factory sounds hold Q values past its five): each heard as named, Q from broad to narrow (4 Dec 2026, the person: "fine" for each; the Enhancer "very subtle", as enhancers are) `#mfx-more-types-heard`
- [x] By ear on the keyboard: each type and its settings, Sound's, None, seamless switching, reconnect `#mfx-hardware`
  - Run sheet steps 4–10 on the keyboard (3 Dec 2026, the person: "fine" for each): None and Effect 2 `#mfx-heard`, Sound's following a new sound `#mfx-sounds-own`, the keyboard effect on every part, seamless switching with a type and with Sound's `#mfx-seamless`, a power-cycle and a preset bringing the effects and an effect's sends back `#mfx-presets`, and the window's lines, send line, fading and text matching what's heard.
  - Each of the 12 types and its main settings, heard as named on the keyboard (3 Dec 2026, the person: "fine" for each) `#mfx-types`
- [x] With the keyboard: where the chorus and reverb take their sound from, the part's sends or each MFX's own (`02`/`03`), and whether the keyboard effect feeds them; then draw the sheet's lines to match `#fx-routing`
  - Heard on the keyboard (3 Dec 2026, `sends --phase`, one phase per 20 s run, order hidden, a plain piano): both sends count and add up, through Effect 1 and through the keyboard effect alike. Clean (THRU): the part's send up, strong reverb; the effect's send up, medium; both 0, none. With a distortion on Effect 1, the part's send gave reverb with the grit still there, the effect's send more reverb and less grit: the part's send seems to take the part before its effect, the effect's send what comes out of it. The app writes no effect sends, and they stand at 0, so an effect's own sound reaches neither the reverb nor the chorus.
- [x] Each effect's own Reverb and Chorus sends (MFX bytes `02`/`03`), in its Output card, written with it and kept through a new type; a line from Effect 1 or 2 to what it sends to: the part's sends take it before its effect, the effect's what comes out (heard, 3 Dec 2026; the person: "yes do whatever makes sense") `#fx-effect-sends`
- [x] With the keyboard: hold each performance pad and read MFX3 and the Setup switches, to see whether the pads use MFX3 `#mfx-pads`
- [x] Decide how the Keyboard effect lives with Func + red pads, which switch MFX3 and write its third setting unseen: keep it and say so, in Help and on its card (the person agreed, 3 Dec 2026) `#mfx-pads-design`
### Later: ideas from the JUNO-DS Parameter Guide (4 December 2026, not started)
Read against the app at the person's request ("see if we are missing any other interesting feature"); none tried on a GO:KEYS yet.
- The MFX controls: each effect's four control slots, a source (the red pad's CC 1, bend, a SYS CTRL) moving one of its settings (the rotary's speed, a wah, a delay's feedback). The app already writes the blocks. Done in 0.8.0: [controls.md](controls.md). `#idea-mfx-control`
- **Parked (the person, 4 Dec 2026: "we are not going to do outside controller for now"):** effect controls from an outside controller: CC 2 (breath), CC 4 (foot controller), CC 11 (expression), as the keyboard's SYS CTRL 3–4 are set. Taken out of the Controls card's From list for now (4 December 2026): the GO:KEYS has nothing that sends them, and the app doesn't pass another keyboard's or pedal's controllers on to it. Needs that routing first, then a by-ear check. Taken out of the modulation routes' From too; a sound's own route on one is still shown and kept. `#idea-outside-controls`
- The sound's other modulation routes made editable (velocity, LFOs, envelopes, key follow as sources), now shown read-only. Done in 0.8.0: [controls.md](controls.md). `#idea-matrix-routes`
- A part's receive switches, Hold above all (the pedal sustaining the right hand, not the bass); they may govern only incoming MIDI, so probe first. `#idea-part-hold`
- Master EQ (three bands) and master tune, in System. **Dropped (4 Dec 2026):** the JUNO-DS MIDI Implementation gives the master EQ no address (only the knobs' assigns, `02 00 40 10`–`13`, name it; this GO:KEYS reads 99, 100, 101, 104: low gain, mid freq, mid gain, high gain), and nothing past the documented System blocks answers. Effect 3 as Equalizer does the job (the person: "i can simply use effect if i want it"). `#idea-master-eq-tune`
- The other 15 MFX structures (effects in series or parallel). Done as Split / Chain only: [chain.md](chain.md). `#idea-mfx-structures`
  - Discussed 4 Dec 2026: only "Chain" (TYPE11, Effect 1 → 2 → 3) adds something; the other orders are the same chain with the slots' types swapped. Heard: a part's choice is where it joins the chain (Effect 2 skips Effect 1). See docs/go-keys-midi.md.
- **Not doing (the person, 4 Dec 2026: the app is to modify and access the keyboard's existing functionality, not create completely new ones):** Local Switch, off: the app playing the notes, for a stepped (chromatic) glide or an arpeggiator (the GO:KEYS has neither). `#idea-local-off`
### Review
- [x] The person tries the effects on the keyboard and approves (4 Dec 2026: "push and tag new release") `#mfx-review`
### Merge review
- [x] Released as 0.7.0: `mfx` fast-forwarded into `main` and tagged `v0.7.0`, at the person's word, without a pull request `#mfx-merge`
