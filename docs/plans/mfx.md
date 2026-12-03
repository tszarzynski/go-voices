# Multi-effects (MFX)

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
  - up to 8 settings that mean what the type's table says.
  - They're keyboard-wide like the reverb: written together with their type, as `Target::Reverb` is (`Target::Effect(unit)`).
  - Each part gets an Effect choice: Effect 1, Effect 2, or None.
    - None sends the part to the Keyboard effect only, so it never skips it.
    - The setting is written as Output Assign 0 with Output MFX Select.
- **Sound's.** The unit's Source is the first part, lowest first, that uses it; with no part, it's THRU. Picking a type sets Source 0 and writes the block.
- **Seamless switching.** A part's spare (n + 4) gets the same Effect choice when its sound is written. If the unit's Source is the old part, it moves to the spare at the switch.
- **Connect, presets, Reset.** Every write path the reverb and chorus use:
  - written on connect only once changed;
  - kept in presets;
  - put back to the keyboard's own by Reset. The keyboard's own state is read on connect, so Reset can restore it.

**Shell (apple/).**
- **Keyboard sheet:** three cards, Effect 1, Effect 2 and Keyboard effect, beside Reverb and Chorus. Each shows its Type, then the type's own settings, labelled from the table.
- **Part editor:** the Effect choice in the Effect sends group, next to the reverb and chorus sends.
- The UI stays generic: settings come from the core with their labels and ranges. No per-type views.

## Decisions
- Units 1 and 2 are shared, and each part picks one (the person chose "Pick a unit per part", 3 Dec 2026).
  - Unit 3 is the Keyboard effect, after the others in the keyboard's structure (TYPE08 kept, not exposed).
- Start with about 12 types, adding more later. The person agreed to "about 12 first" on 3 Dec 2026. Proposed set:
  - SUPER FILTER, PHASER, FLANGER, CHORUS, TREMOLO, AUTO PAN, SLICER, ROTARY;
  - OVERDRIVE, DISTORTION, DELAY, TAPE ECHO.
- None goes to the Keyboard effect rather than Output Assign A, so the Keyboard effect applies to every part.
- Not now:
  - the MFX controls (red pad, SYS CTRL 1, driving an effect setting);
  - the other 15 structures;
  - the sends from an MFX to the chorus and reverb.
- Tracked in Blume (the person: "Yes, track it").

## Tasks
### Plan
- [x] Find the MFX on the GO:KEYS: read, A/B by ear, the probe script `#mfx-probe`
- [x] Correct the docs: "no MFX" was wrong `#mfx-docs`
- [x] Choose how parts share units, and the first types `#mfx-decide`
### Build
- [ ] The first types' tables `#mfx-tables`
  - [ ] Probe: read the MFX of every catalogue sound on a spare part, to find a sound per type, its real values and slots `#mfx-scan`
  - [ ] Each type's settings from the Parameter Guide, checked against the scan `#mfx-type-lists`
  - [ ] `mfx` module: the table, encoding (rates, gains, nibbles), unit tests on the bytes `#mfx-module`
- [ ] Core settings `#mfx-core`
  - [ ] Effect units' Type and settings, written together with `Target::Effect(unit)` `#mfx-unit-settings`
  - [ ] The part's Effect choice (Effect 1, Effect 2, None), written as Output Assign and MFX Select `#mfx-part-choice`
  - [ ] Sound's: the unit's Source follows the first part that uses it `#mfx-source`
  - [ ] Seamless switching: the spare gets the part's choice, and the Source moves with it `#mfx-spares`
  - [ ] Connect, presets, Reset: written once changed, kept, and put back to the keyboard's own `#mfx-persist`
  - [ ] View model: cards and the part's choice, settings shown and dimmed by type `#mfx-view`
- [ ] Mac app `#mfx-shell`
  - [ ] Keyboard sheet: Effect 1, Effect 2 and Keyboard effect cards `#mfx-sheet`
  - [ ] Part editor: the Effect choice in Effect sends `#mfx-part-ui`
  - [ ] Help text and wording `#mfx-help`
- [ ] Update docs/go-keys-midi.md with each type's slots as checked `#mfx-docs-types`
- [ ] Commit on a feature branch `#mfx-commit`
### Test
- [ ] `just` passes; unit tests on the bytes, presets and spares `#mfx-unit-tests`
- [ ] By ear on the keyboard: each type and its settings, Sound's, None, seamless switching, reconnect `#mfx-hardware`
### Review
- [ ] The person tries the effects on the keyboard and approves `#mfx-review`
### Merge review
- [ ] The person reviews the pull request and merges `#mfx-merge`
