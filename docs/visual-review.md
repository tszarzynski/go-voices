# Visual language review

8 December 2026, on `p6-looper`. This compares the main window (parts, browser and Edit panel), Effects, the Layers and Drum Kit editors, and the Looper. Each finding proposes one rule. Nothing has been changed yet; the rules marked **Decide** need your choice first.

## What's already consistent

- **Lanes.** The looper's lanes copy the parts editor: a silver lane per part, the selected one lit and taller, round outline buttons on it and small icons on the others.
- **Tooltips.** Every tooltip is `tip(what it is, how to use it)`.
- **Spacing and corners.** These come from one scale (`joined`, `tight`, `gap`, `page`, `section`, `radius`).
- **Pads.** Wine pads with silver for "on" are used for choices in Effects, the Edit panel and the editors (`FlatButtonStyle`, `EditPadStyle`, `ToggleGroup`).

## 1. Buttons: three weights, with a fourth that just crept in

| Weight | Looks like | Used for | Where |
|---|---|---|---|
| Pad | wine, small caps, dotted | actions and choices on the keyboard's terms | Save, Effects, Reset…, Split/Chain, Stop All (looper) |
| Round | outline circle, filled when on | a selected lane's actions | parts editor, looper |
| Icon | plain glyph, dim, brighter when on | the same actions on a lane that isn't selected | parts editor, looper, star |
| **Quiet (new)** | panel grey, normal case, no dots | frequent, low-stakes buttons | looper scene buttons (▶ Main, ▶ 2…), Launch ¼ 1 2, the Timing icon |

The quiet buttons are the "lighter" look you liked. They exist only in the looper, built by hand each time.

**Rule:** make Quiet a real style (`QuietButtonStyle`, silver text when on). Use it for frequent controls you press many times while playing. Keep pads for actions that change or save something (Save, Reset, Stop All, Wiring).

**Decide:** where else Quiet should replace pads. Candidates:
- the Edit panel's tabs
- Help and About
- the Split/Chain choice

### Specific mismatches

- **Launch quantise** (`¼ 1 2 bar`) is plain text. Every other one-of-N choice in the app is a `ToggleGroup` of pads with the chosen one silver (Split/Chain, Filter Off/Low/High). It should be a group, Quiet or pad depending on the decision above.
- **Timing** is a popover with system `Stepper`s, the only system steppers and the only popover in the app. The app's own number control is the `− value +` row in `Controls.swift`. Use that, and put Timing in the Keyboard Settings sheet next to the P-6 tempo note, where other device settings live.
- **The looper header** shows the P-6 as a title plus grey text (`P-6  Playing · 122 BPM`). The main window shows a device as a pad with an LED (`● GO:KEYS MIDI BLUETOOTH`). Show it as `● P-6 USB` the same way, with `Playing · 122 BPM` and the beat dots after it.

## 2. What "on" looks like: four different ways today

| Where | On | Off |
|---|---|---|
| Pads | silver | wine |
| Round buttons | filled with the pad's text colour | outline |
| Icons (parts lanes) | pad text colour | dim |
| Icons (looper lanes) | **red** (Arm, Record) | dim |

The red-tinted icon is new. The theme reserves red for "the keyboard's red: what's on, and what's changed", and it already marks Edited, changed knobs and recording.

**Rule:**
- Red means **live or changed**: recording, armed, edited.
- Everything else that's simply "on" uses the lane's own on-colour (pad text). So Arm stays red, as Ableton's does; Mute, Solo and Overdub use the pad colour.

This is the rule the looper mostly follows already. Write it into `Theme.swift` so it stays that way.

## 3. Text

- **Big names.** The selected lane's name is set as `.ui(21, semibold)` by hand in three places (parts editor, looper, editor window), and Help has its own 26. Add it to `GoKeysText` as `.lane`.
- **Labels.** The looper's header word `Launch` is in normal case; every other control label is small caps (`WIRING`, `TYPE`, `SCENES`). Make it `LAUNCH`.
- **Lane tags.** The parts lanes show settings as readout text, `MIDI only · Channel 1`, right-aligned. The looper lanes show them as icon + word (cable icon + `P-6`, loop icon + `Free`) after the name. **Decided (8 Dec):** the main window's text style. It's quieter and the words say enough. The looper lanes move to it: `GO:KEYS · 4 bars`, right-aligned, no icons.
- **Icon sizes.** There are 36 hand-sized icons, at 8, 9, 10, 11, 12, 13 and 14 pt. Use three: **inline** 11 (next to text), **icon button** 12, **round button** 14.

## 4. Right-click menus

Today each window has its own habits. The most visible differences:

- **Naming the object.** Some menus repeat the object's name in every item (`Edit Part 1`, `Mute Part 1`, `Duplicate Part 1`); others don't (`Rename…`, `Clear`).
- **On/off items.** Some flip the item's name (`Mute` ⇄ `Unmute`, `Overdub` ⇄ `Stop Overdubbing`, `Play Part 1 from MIDI Only` ⇄ `…from the Keys`); others use a tick (`Play Once ✓`, Source, Length).
- **Dividers.** Only the Layers and Drum Kit editors use them.

**Rules:**

1. **Order:** Open/Edit · Rename… — then settings (ticked) — then actions — then copy/paste/duplicate — then Reset / Clear / Delete. Put a divider between groups. Anything destructive goes last.
2. **On/off settings are ticked items with a fixed name** (`Mute ✓`, `Solo ✓`, `Play Once ✓`, `MIDI Only ✓`, `Overdub ✓`). Never flip the wording.
3. **One-of-N choices are a titled section of ticked items** (as Source and Length are now).
4. **Don't repeat the object's name**: you right-clicked it. The exceptions are Copy and Paste, which say what's on the clipboard (`Copy C2`, `Paste C2 on D2`).
5. **macOS Title Case**, and `…` on items that ask for more (`Rename…`, `Choose…`).
6. **The same action has the same name everywhere**: in the menu, on the button and in the tooltip.

### Each menu, now → proposed

**Part (parts editor)**
- Now: Edit Part 1 · Mute Part 1 · Solo Part 1 · Play Part 1 from MIDI Only · Duplicate Part 1 · Copy Settings to ▸ · Remove Part 1
- Proposed: Edit — Mute ✓ · Solo ✓ · MIDI Only ✓ — Duplicate · Copy Settings to ▸ — Remove

**Preset (sound list)**
- Now: Update with what's playing · Revert to Saved · Rename… · Delete
- Proposed: Rename… — Update with What's Playing · Revert to Saved — Delete

**Sound (sound list)**
- Now: More Like This · New with This Sound
- No change.

**Knob**
- Now: Reset · Sound's
- Proposed: Reset · **Use the Sound's Value**. "Sound's" on its own doesn't say what it does.

**Layer card**
- Already follows the rules: toggle — Copy · Paste — Reset.
- One change: its on/off item flips its name. Make it `On ✓`.

**Drum Kit pad**
- Copy C2 · Paste … on C2 — Reset C2.
- Already right.

**Effect block**
- Now: Reset Effect 1 Settings · Copy Effect 1 to ▸
- The button next to it says `Reset Effect 1` and does the same thing.
- Proposed: Reset — Copy to ▸. The button stays `Reset Effect 1`, because a button has no object to imply.

**Part card in Effects**
- Now: Effect 1 · Effect 2 · No effect (no tick, sentence case)
- Proposed: a section **Effect** with ticked `Effect 1` / `Effect 2` / `None`, like Source and Length.

**Looper part**
- Source ▸ ✓ / Length ▸ ✓. Already follows the rules.
- Add **Arm ✓** and **Mute ✓** at the top, so everything on the row's buttons is also in its menu, as on the parts lanes.

**Looper clip**
- Now: Overdub / Stop Overdubbing · Quantise / Undo Quantise · Play Once ✓ · Double · Rename… · Record Again · Clear
- Proposed: Rename… — Play Once ✓ · Overdub ✓ — Quantise · Undo Quantise (shown only when it applies) · Double · Record Again — **Delete**
- Use Delete rather than Clear, as for presets and in Ableton. ⌫ already does it.

**Looper scene**
- Rename… — already right.

**Route (Layers)**
- Remove Route → **Remove**.

## 5. Naming

| Thing | Now, in different places | Proposed |
|---|---|---|
| The keyboard | GO:KEYS, the keys, Keys, the keyboard | **GO:KEYS** for the device; "the keys" only for the physical keys (key ranges, "All keys") |
| Stopping | Stop All Sound (Keyboard menu), Stop All (Devices sheet), Stop All (Looper, stops clips) | **Stop All Sound** for the panic; **Stop All Clips** in the looper (Ableton's name). Today two different things are both called "Stop All". |
| A part's MIDI-only setting | MIDI only, MIDI Only, Play from MIDI Only | **MIDI Only** (Title Case in menus, small caps on pads) |
| Rename dialogs | "Name Clip" + Name, "Scene name" + Rename, preset + Rename | Title **Rename Clip / Rename Scene / Rename Preset**, button **Rename**, message "Empty for none." |
| Removing | Remove Part, Remove Route, Delete (preset), Clear (clip) | **Remove** for something in an arrangement (part, route); **Delete** for something saved or recorded (preset, clip) |
| Length | Free, 1 bar, 2 bars | keep |

## 6. Other

- The looper's tooltips write "Click" and "Right-click" directly; the rest of the app uses `Wording.tap` and `Wording.menu`, so they read right on iPad. This only matters if the looper reaches iPad or Android. Change it when it does.
- The cursor on a clip is a white 25% wash. Lists show their selection with `selectedRim` (a lighter fill). These are near enough to keep; just name the cursor wash as a token.

## Decisions (8 December 2026)

- **Quiet buttons:** try them in place of pads for the Edit panel tabs, Help and About, and Split/Chain.
- **Clip "Clear" → "Delete".**
- **Lane tags:** the main window's readout text, everywhere.

## Order to do it in

1. Menus and naming (sections 4 and 5): small edits, no visual risk.
2. Text and icon tokens (section 3), and the on/off colour rule (section 2): mostly mechanical.
3. Button weights (section 1): the visible change, once Quiet is decided.
