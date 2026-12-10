# Effects in a chain: a Split / Chain switch

> **History.** Done and released (0.9.0, 5 Dec 2026); both known issues resolved 5 Dec 2026.

## Outcome
From the Effects window, a person picks how the keyboard's three effects are wired:
- **Split** (as now, the GO:KEYS's own): each part goes into Effect 1 or Effect 2, side by side, then every part into the keyboard effect.
- **Chain**: Effect 1 → Effect 2 → Effect 3, one after another. A part's effect choice is where it joins: Effect 1 (all three), Effect 2 (2 and 3), or Effect 3 only.

The window draws the wiring picked; presets, reconnect and New keep it.

## Acceptance checks
- Split writes structure TYPE08 (`10 00 00 37` = 7), Chain TYPE11 (= 10); a preset, a reconnect and New write it as the app has it, New and a fresh start Split — unit: app tests `#chain-bytes`
- In Chain, a part's choice reads Effect 1 / Effect 2 / Effect 3 only, and writes the same Output MFX Select as in Split (0, 1, 2) — unit: app tests `#chain-choice`
- The Effects view in Chain: the third effect is "Effect 3", each part joins where it picks, a flow line saying so — unit: view tests `#chain-view`
- The effects' control channels and the sound's own sources still reach the right part in Chain — unit: app tests `#chain-channels`
- On the GO:KEYS: Chain heard (a part into Effect 1 through all three, into Effect 2 skipping Effect 1, and on through Effect 3), and back to Split as before — manual `#chain-heard`
- Effect 1's and 2's own chorus and reverb sends in Chain: what they do found by ear and said in the window — manual `#chain-sends`
- `just` (fmt, pedantic clippy, tests) passes — unit `#chain-checks`

## What the keyboard does
- **Structure:** Performance Common `37`, 0–15 for TYPE01–16. This GO:KEYS reads TYPE08: MFX1 and MFX2 side by side, both into MFX3. TYPE11 is MFX1 → MFX2 → MFX3 (JUNO-DS Parameter Guide p. 24).
- **Heard (4 Dec 2026, `tools/probes/mfx.py chain`):** in TYPE11, a part into MFX2 skips MFX1; what goes into MFX1 comes out through MFX3. A part's Output MFX Select (part `20`: 0–2) is where it joins.
- **The app's "No effect"** already writes MFX3 (2): in Split straight to the keyboard effect, in Chain Effect 3 only. So the part's setting keeps one meaning, its entry point.
- **Sends mid-chain (heard, 4 Dec 2026):** MFX1's own reverb send still works in TYPE11 with MFX1 first in the chain: at 127 a tail, at 0 none.

## Approach
**Core.**
- A keyboard-wide setting, `Control::EffectChain` (0 Split, 1 Chain), written as `37` = 7 or 10. Kept with the effects in presets; written on connect and preset recall; New and its default Split (the keyboard's own).
- Names follow it: in Chain the third unit is "Effect 3" (`Unit::title` gains the structure); the part's Effect choices read "Effect 1", "Effect 2", "Effect 3 only"; the Part tab's line and the help say what each does.
- The control channel of Effect 2 in Chain: the first part into Effect 1 or 2 (both reach it); Effect 3's stays the first part (all reach it).
- "Sound's" on Effect 1 or 2 keeps taking the sound from the first part that picks it, as now.

**Effects window.**
- A Split / Chain choice at the top of the flow.
- Chain draws parts → Effect 1 → Effect 2 → Effect 3 → out, each part's line into the effect it joins at.
- Effect 1's and 2's own sends drawn as the keyboard turns out to do them.

## Decisions
- Only Split (TYPE08) and Chain (TYPE11): the other chain orders are the same chain with the slots' types swapped, and the side-by-side mixes add little (the person: "do we need all of them though", 4 Dec 2026).

## Known issues (parked, 4 Dec 2026: the person agreed to note them and go on)
- **Both resolved, 5 Dec 2026.** Seamless switching and its spare parts are gone (Patch Remain keeps held notes instead). The first issue wasn't about spares: an effect left to "Sound's" that no part picks has no sound to copy and kept the last type written (read: Effect 2 at source 0, still the Equalizer just picked), which parts joining before it in Chain went through. It's now written as Thru (source 0, type THRU), read back on the keyboard. The second, retried with real parts (Fonky Fonky into Effect 1, Fuzz Gtr into Effect 2, both Sound's): part 1 played, gritty through Fuzz Gtr's effect in Chain and clean in Split, as wired (the person: "yes clean now").
- in Chain, an effect left to "Sound's" that no part joins still copies some part's sound's effect, and the parts joining before it go through it: heard, with Effect 2 copying the spare part 5 (sin(EP)) and then part 1, Fonky Fonky changed. Switching it off (`01 00 00 0B` = 0) didn't take the copy away; not tried further. Way out if needed: no "Sound's" for a later effect in Chain. `#chain-sound-s-idle`
- Not understood: in Chain, with Fuzz Gtr written to the spare part 5 (keys parked) and Effect 2 copying it, Fonky Fonky on part 1 was silent; in Split, sound. Still silent with Effect 2 switched off, and with it its own settings, type Thru (source 0). `#chain-silent-spare`

## Tasks
### Plan
- [x] Find where a part joins the chain, by ear (`tools/probes/mfx.py chain`) `#chain-probe`
### Build
- [x] The structure setting: written, kept in presets, on connect, New `#chain-setting`
- [x] Names and choices in Chain: Effect 3, the part's choices, the Part tab's line, help `#chain-names`
- [x] Control channels in Chain `#chain-channels-code`
- [x] The Effects window: the switch, and the chain drawn `#chain-ui`
- [x] README, help, docs/go-keys-midi.md `#chain-docs`
- [x] Commit on a feature branch (`chain`) `#chain-commit`
- [x] Found while testing: seamless switching left the old sound playing new notes (with no zone 1–4 on, the GO:KEYS plays part 1); the old part is now parked over note 0 instead of switched off (the person: "works", 4 Dec 2026) `#seamless-parked`
- [x] Review: could a key shifted down to note 0 sound the parked part? Heard no: Octave down to the bottom, one click JUNO Piano 1 → Sinep, the lowest keys played Sinep only (4 Dec 2026) `#seamless-parked-low`
### Test
- [x] `just` passes; unit tests on the bytes, the choices, the view, the channels `#chain-unit`
- [x] On the GO:KEYS, by ear, small steps: Chain through all three, from Effect 2, Effect 3 only, the sends; back to Split `#chain-hardware`
### Review
- [x] The person tries it with the GO:KEYS (5 Dec 2026: the two known issues retried, see above) `#chain-review`
