# Controls: MFX controls and the sound's other modulation routes

> **History.** Done and released (0.8.0, 4 Dec 2026).

## Outcome
From Go:Voices, a person decides what moves what:
- **Effect controls:** a picked effect type gets up to four controls. Each one is a source (the red pad, the silver pad, or a controller), the setting of the effect it moves, and by how much.
- **Modulation routes:** the sound's routes other than the red pad's can be edited. Each has:
  - a source: velocity, key follow, the LFOs, the envelopes, bend, a controller, or tempo;
  - up to four targets, each with an amount;
  - for each target, the layers that follow it (On, or Reverse).

## Acceptance checks
- An effect control's source, setting and amount are written at the effect's `05…10`, its setting as the type's own index among the settings the guide marks `#` — unit: mfx and go_keys tests `#ctrl-bytes`
- Each type offers exactly the settings the Parameter Guide marks `#`, in its order (pairs marked `#1`/`#2` as one) — unit: mfx tests `#ctrl-targets`
- An effect's control channel is the channel of the first part that uses it, so the pads reach it, and it follows that part when it moves to its spare — unit: app tests `#ctrl-channel`
- The red pad moving an effect setting (e.g. Rotary speed, Delay feedback) is heard on the GO:KEYS, on each of the three effects — manual `#ctrl-heard`
- A route's source, targets, amounts and each layer's On/Off/Reverse are written as the guide lays them out (common `2B + 9r`, tone `17 + 4r + m`) — unit: layer tests `#route-bytes`
- Editing an other route never changes which route the red pad drives — unit: layer tests `#route-pad-kept`
- A route from velocity, an LFO or an envelope to a target is heard as set — manual `#route-heard`
- Presets keep both, a reconnect writes them again; Changed lists a changed route, and Reset puts it back (effect controls, as the effect's other settings, are reset in the Effects window) — unit: app tests `#ctrl-persist`
- `just` (fmt, pedantic clippy, tests) passes — unit `#ctrl-checks`

## What the keyboard does (from the JUNO-DS MIDI Implementation and Parameter Guide)
- **An MFX block's controls:**
  - `05`–`0C` are the four (source, sens) pairs;
  - `0D`–`10` are what each control moves (assign 1–4).
  - Source: 0 off, 1–95 CC, 96 bend, 97 aftertouch, 98–101 SYS CTRL 1–4.
  - Sens: −63…+63, written 1–127.
  - Assign: 0 off, or n for the type's n-th setting marked `#` in the guide (p. 40 on). A `#1`/`#2` pair (Pitch shifter's Coarse and Fine) counts as one.
- **A control only listens on its effect's control channel:**
  - MFX1's is Performance Common `0D`, MFX2's and MFX3's are `35`–`36`;
  - each is 0–15 for channels 1–16, or 16 for off;
  - this GO:KEYS read 16 (off) for MFX2 and MFX3.
- **The pads:** the red and silver pads send CC 1 and bend on every playing part's channel (part n on channel n), so one channel is enough.
- **No note values:** a setting set to a note value can't be moved by a control (guide p. 40). The app says so on the card.
- **Matrix routes:** four per sound, in the patch's common block from `2B`, 9 bytes each: a source, then 4 × (target, amount ±63 written 1–127).
  - Each tone has a switch per route and target at `17 + 4r + m`: 0 off, 1 on, 2 reverse.
  - Sources run to 109, targets to 33 (`MOD_TARGETS`); targets 30–33 (MFX1–4) move the sound's own effect's controls.
  - The app already reads and shows the routes, read-only, in the Modulation block.

## Approach
**Effect controls (core).**
- **The type tables:** `mfx.rs` gets each type's controllable settings, in the guide's order, as references to the type's own settings (or a label for a pair). They're taken from the Parameter Guide and checked against the INTEGRA-7 map's `MFX_CONTROL_TARGETS` for the types the two share.
- **The unit's settings:** each effect unit gets four controls (source, setting, amount). They're written in the same block, together with its type and settings, through `Target::Effect(unit)`. Picking another type resets the controls (their settings no longer mean the same).
- **Sources offered:**
  - Off, Red pad (CC 1), Silver pad (bend), and the sustain pedal (CC 64);
  - not aftertouch (the GO:KEYS keys don't send it), nor the SYS CTRLs (SYS CTRL 1 is the red pad's CC 1 anyway).
- **The control channel:** written with the unit, as the channel of the first part that uses the unit, lowest first. For the Keyboard effect, that's the first playing part. It moves to the spare in seamless switching, as the unit's Source does, and is set to off while no control has a source.
- **Sound's:** the unit plays the sound's own effect with its own controls. The app shows none and edits none.

**Modulation routes (core).**
- **One generic route editor** for the routes that aren't the red pad's. The red pad's keeps its own settings (Moves, the layers' Follows).
- **New edits:** route source, route target n, route amount n, and layer l's switch for route r target m (Off, On, Reverse). They go through the same layer-edit path as now, so Changed, Reset, Compare and presets work.
- **Add route:** takes the last free route, so the red pad keeps the first free one. **Remove** sets the route's source and targets to off.
- **The pad's route stays put:**
  - an other route can't take CC 1 or SYS CTRL 1 as its source (the red pad's), so `modulation_route` keeps finding the same route;
  - a test pins this down.
- **Sources offered:** Velocity, Key follow, LFO 1 and 2, the pitch, filter and amp envelopes, Bend (silver pad), Tempo, and the sustain pedal (CC 64).
- **Targets offered:** all of `MOD_TARGETS` but the TMT (layer switching) and the MFX controls, which need settings elsewhere to mean anything. A route the sound already has with one of those keeps it, and it's shown by name.

**Mac app.**
- **Effects window:** a Controls card for a picked type, with four rows (source, setting, amount) and a note on note-valued settings. Sound's shows no card.
- **Layers tab, Modulation block:** the other routes, now editable. Each route is a card with its source, then its targets, each with an amount and the four layers as Off/On/Reverse chips. There's an Add route button while a route is free, and a Remove in each route's menu.
- The UI stays generic: choices and ranges come from the core.

## Decisions
- Tracked in Blume at first (the person: "Yes", 4 Dec 2026); Blume since removed.
- The other routes are edited in the Layers tab's Modulation block, where they're shown now (the person chose "In the Modulation block", 4 Dec 2026).
- Effect controls are a Controls card per effect in the Effects window, all four slots (the person chose "A Controls card per effect", 4 Dec 2026).
- Not now: driving the sound's own effect's controls from a route (targets MFX1–4), and the Func + red pads' own use of MFX3 (the keyboard does it unseen).
- Built (4 Dec 2026):
  - Effect control sources offered: Off, Red pad (CC 1), Silver pad (bend), Pedal (CC 64). CC 2, CC 4 and Expression (CC 11) were offered at first and taken out (the person: "trim the list for now, but take a note of that", 4 Dec 2026): on the GO:KEYS alone nothing sends them. Taken out of the routes' From as well (the person: "yes"); a sound's own route on one is still shown. Noted in `docs/notes/plans/mfx.md`, Later.
  - Muting a part only sets its level to 0, so the keyboard still sends the pads on its channel: the Keyboard effect's controls listen on part 1's channel (the spare's while it plays).
  - The control channel: an effect with a picked type, the part's; Sound's or Off, off (16), as the GO:KEYS has all three after switching on (read 4 Dec 2026), so factory sounds' own controls behave as before, whatever was picked earlier. (From the code review.)
  - Each type's controllable settings: the guide's `#` marks, checked against the INTEGRA-7 Editor's lists for the types the two share. The guide's text came out of the PDF in mixed-up columns, so a few were taken from the INTEGRA-7 where it has the same type: Step filter, Phaser, Super filter. Overdrive and Distortion have no Tone on the JUNO-DS. The step types end with Restart steps (Step Reset).
  - Effect controls aren't in the Changed tab, as an effect's other settings aren't: they're keyboard-wide, not the part's.
  - A route of the sound's own: a newly set target moves every playing layer, until some are set apart. Velocity is its first source. The layer switch is a button stepping Off, On, Reverse.
  - Heard (4 Dec 2026): the silver pad moves an effect setting both ways from its middle (right as the amount's sign, left the other way); with Bend range 0 it moves only the effect. The help says so.
  - Heard (4 Dec 2026): a switch destination (Rotary's Speed) flips each time CC 1 rises past halfway rather than following it; the help says so.
  - The undo of the red pad's claimed route (`stale_routes`) now only undoes CC 1 given for the red pad, so a route of the sound's own keeps its source.

## Tasks
### Plan
- [x] Read the routes, the MFX blocks, the guide's MFX control and Matrix control sections `#ctrl-read`
### Build
- [x] Effect controls `#ctrl-mfx`
  - [x] Each of the 47 types' controllable settings from the guide, checked against the INTEGRA-7 map `#ctrl-mfx-targets`
  - [x] Unit settings: four controls, written with the type; a new type resets them `#ctrl-mfx-settings`
  - [x] Control channel: the first part that uses the unit, moving with seamless switching; off with no control `#ctrl-mfx-channel`
  - [x] Presets, connect, Reset `#ctrl-mfx-persist`
  - [x] View model and the Controls card in the Effects window `#ctrl-mfx-ui`
- [x] Modulation routes `#ctrl-routes`
  - [x] Route edits: source, targets, amounts, each layer's Off/On/Reverse; the red pad's route kept `#ctrl-routes-edits`
  - [x] Add and remove a route `#ctrl-routes-add`
  - [x] View model and the editable route cards in the Modulation block `#ctrl-routes-ui`
  - [x] Changed tab: a changed route, whole, with its reset `#ctrl-routes-changed`
- [x] Help text, README, docs/go-keys-midi.md (control channels) `#ctrl-docs`
- [x] Commit on a feature branch (`controls`) `#ctrl-commit`
### Test
- [x] `just` passes; unit tests on the bytes, the targets, the channel, the pad route kept, presets `#ctrl-unit`
- [x] Look at both in the running app `#ctrl-look` — the person used both on the Mac
- [x] On the GO:KEYS: the red pad moving an effect setting (Effect 1, the keyboard effect), and a route from velocity heard `#ctrl-hardware`
- [x] `tools/probes/mfx.py listen`: what the pads send, read only `#ctrl-listen`
### Review
- [x] The person tries both with the GO:KEYS (silver pad and Bend range 0 heard; "commit and push new version", 4 Dec 2026) `#ctrl-review`
### Merge review
- [x] Released as 0.8.0: `controls` fast-forwarded into `main` and tagged `v0.8.0`, at the person's word, without a pull request `#ctrl-merge`
