# Visual language review

> **History.** Seven review passes (8–9 Dec 2026), all carried out. The rules they settled are in [Design system](../design-system.md), Rules; the one item still open (quieter scroll bars) is in [status.md](status.md).

The current system, as a reference, is in [Design system](../design-system.md); this page is how it got there.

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
| Stopping | Stop Sound (Keyboard menu), Stop All (Devices sheet), Stop All (Looper, stops clips) | **Stop Sound** for the panic; **Stop Clips** in the looper (Ableton's name). Today two different things are both called "Stop All". |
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

---

# Second pass (8 December 2026, from screenshots of the main window, Effects and the Looper)

## Where the first pass stands

| First-pass item | Status |
|---|---|
| Quiet button style | Done. But applying it to Wiring was wrong, see A1. |
| Launch as a group of buttons, LAUNCH in caps | Done |
| Clip Clear → Delete | Done |
| Looper lanes in the main window's text style | Done, but it truncates and "Free" says too little, see B1 |
| Right-click menu rules (order, ticks, no repeated names, dividers) | **Not done.** Only the clip menu changed. |
| Naming: Stop All twice, GO:KEYS vs keys, rename dialogs, Remove/Delete | **Not done** |
| Red only for live or changed | **Not done.** Looper Arm and Record icons still turn red on a grey row. |
| Text tokens (lane name size, three icon sizes) | **Not done** |
| P-6 shown like the GO:KEYS status | **Not done** |
| Timing: popover and system steppers | **Done** (9 December): in the Devices sheet's P-6 card, with the app's − value + pads |
| Effects menu names (Reset … Settings vs Reset …; Effect / No effect) | **Not done** |

So most of the first pass is still open. Only its three decisions were built.

## A. Visual language

**A1. Two looks for one kind of control in the same window.** In Effects, Wiring (Split / Chain) is now Quiet, while Filter (OFF / LOW PASS / HIGH PASS) right under it is pads. Both are one-of-several sound settings. The Quiet rule was meant for things you press while playing, or that only change what's shown. Wiring changes the sound.
**Fix:** Wiring goes back to pads.
**Rule:** if it changes the sound or the song, it's a pad. If it only changes the view or is pressed often while playing (tabs, scenes, launch quantise), it's Quiet.

**A2. Quiet buttons use the monospaced readout type** (`Part`, `Split`, `½ bar`). In a row with COMPARE and RESET PART, the tabs look like values, not buttons.
**Fix:** Quiet buttons use the plain UI type (`row`) in normal case. Mono stays for values only: numbers, addresses, ranges, settings lines.

**A3. Settings lines change case window by window.**
- The main window writes `MIDI only · Channel 1` and `Reverb 50 · Chorus 60`.
- Effects cards write `filter Off`, `level 127` and `time 1200 ms`, in lower case.

**Fix:** sentence case everywhere: `Filter off`, `Level 127`, `Time 1200 ms`.

**A4. The one text-in-a-circle round button.** EDIT on the selected part is the only round button with a word; the rest are icons. That's fine, it's the main action. But on the selected row it's filled while MIDI only (the mic) is also filled. Filled means "on" for the mic and "main action" for EDIT.
**Fix:** EDIT as an outline like the others, or keep it filled and make it the only filled-by-default button. **Decide.**

**A5. Red icons on grey rows.** In the looper, Arm and Record turn red on unselected rows. No icon in the main window does that. This is the first pass's colour rule. **Fix:** red only for recording and armed, which is what Arm and Record are, so keep it. Make sure nothing else turns red, and write the rule down. (It's this way already; it just needs recording.)

**A6. Device status.** The main window has `● GO:KEYS MIDI BLUETOOTH` as a pad. The looper has `P-6` as a bold title with `Stopped · 122 BPM` in grey.
**Fix:** `● P-6 USB` the same way, followed by `Stopped · 122 BPM`.

**A7. Hint text in the diagram.** Effect 3's `Func + red pads` reads as a value, but it's an instruction (how to change it on the keyboard). It's in the same mono as `level 127`.
**Fix:** say it in words in the tooltip, and on the card write `Off` and, under it, `Set on the keyboard`.

## B. Information architecture

**B1. Looper row text.** It sits in the name column, so it collides with the sound's category (`Other…  P-6…`, `P-6 · F…`). The main window puts its row text at the right, before the buttons, where there's room. The looper has the same room, between the last slot and the buttons.
**Fix:** move it there, right-aligned, as in the main window.

**B2. Rows repeat the default.** Every row says `P-6 · Free`, including `No part` rows. The main window does the same with `All keys`, but there the text is the part's key range, which you need. Here it's noise until something differs.
**Fix:** on unselected rows, show only what's not the default. On the selected row, show everything. **Decide:** or keep it on every row, as the main window does.

**B3. Slots show a bare number** (`2`). Read cold, it could be a scene, a count or a take.
**Fix:** `2 bars`, or the clip's name.

**B4. One window, three kinds of Stop.**
- The Keyboard menu's Stop Sound and the Devices sheet's Stop All both silence the keyboard.
- The looper's STOP ALL stops its clips.

**Fix:** `STOP CLIPS` in the looper; `Stop Sound` in both other places.

**B5. Where settings live.**
- The P-6 tempo note is in Keyboard Settings.
- The Bluetooth delays are in a popover in the looper.
- Source and Length are in a right-click menu.

The delays are set once per setup, like the tempo. **Fix:** move Timing into Keyboard Settings, under a P-6 heading with the tempo note, and drop the popover. Source and Length stay in the right-click menu (Ableton puts them on the track, but there's no room on a row).

## C. Copy

### Row text in the looper
`Free` alone means nothing, and `P-6` is a device, not a setting. They should say what each part of the line is, as `Channel 1` does in the main window:

| Now | Proposed |
|---|---|
| `P-6 · Free` | `From P-6 · Any length` |
| `GO:KEYS · 4 bars` | `From GO:KEYS · 4-bar loops` |
| Length menu: `Free: until Record again` | `Any length (press Record to end)` |

### Buttons, everywhere

| Where | Now | Proposed | Why |
|---|---|---|---|
| Part settings (many) | `SOUND'S` | `FROM SOUND` | "Sound's" is a possessive with no noun. The choice means "as the sound has it". |
| Edit panel tab | `Changed` | `Changes` | It's a list of changes, not a state. |
| Edit panel | `RESET PART` | keep | — |
| Effects | `RESET EFFECT 1`, `RESET ALL EFFECTS` | keep | — |
| Effects card menu | `Reset Effect 1 Settings` | `Reset` | Same action as the button; the menu implies the object. |
| Effects diagram | `NO EFFECT`, `DRY`, `OUT` | `NO EFFECT`, `DRY`, `OUT` | Keep. |
| Main header | `EFFECTS` | keep | — |
| Looper header | `P-6` + `Stopped · 122 BPM` | `● P-6 USB` + `Stopped · 122 BPM` | A6 |
| Looper | `STOP ALL` | `STOP CLIPS` | B4 |
| Looper scenes | `▶ Main`, `▶ 2` | keep | — |
| Looper Launch | `½ bar · 1 bar · 2 bars` | keep | — |
| Looper granular row | `Off` | `Off` / `Heard` | "Off" reads as the P-6 being off. It's the P-6's own granular sound. |
| Looper slots | `2` | `2 bars` | B3 |
| Octave | `−` `0` `+` | keep | — |
| Main row | `Add part` | keep | — |

### Icon-only buttons (looper)
Arm, Record, Capture, Overdub, Stop and Mute have only tooltips. Arm (radio waves) and Capture (arrow into a tray) aren't icons anyone would guess.
**Fix:** keep the icons, but on the selected row put a small caps label under each round button (`ARM`, `REC`, `CAPTURE`, `OVERDUB`, `STOP`, `MUTE`), as a hardware panel prints names under its buttons. **Decide.**

## Proposed order

1. **Fixes that undo my mistakes:** Wiring back to pads (A1); looper row text moved and reworded (B1, C).
2. **Copy:** FROM SOUND, Changes, STOP CLIPS, `2 bars`, Effects settings in sentence case, the Effect 3 hint.
3. **First-pass leftovers:** menus and naming, the colour rule written down, text tokens.
4. **IA moves:** Timing into Keyboard Settings, P-6 status pill.
5. **Decide first:** EDIT outline or filled (A4); defaults on every row or not (B2); labels under the round buttons.

## Components and constants (third pass)

One place for each thing said or drawn more than once.

- **Core words**: `shared/src/words.rs`. Every label said in three or more places (130 of them: settings, effect types, `From sound`). Values and units stay in their tables.
- **App words**: `Wording`. App and window names (`Wording.Window`), menu items (`Wording.Item`: Reset, Rename…, Remove, Delete, Mute…), `bars(n)`, Off, Changed. Hints use `Wording.tap`, `doubleTap`, `menu`, `menuFirst`, `tapping`, never "Click".
- **Symbols**: `Symbol`. One symbol per meaning (Mute, Solo, MIDI Only, Arm, Record, Capture, Effects, Back…).
- **Type**: every text is a `GoKeysText` role (`.part` for the large lane name, `.display` for About), set with `.goKeys(role, color:)` or `.goKeysType(role)` inside styled buttons. No `.font(.ui(…))` outside Theme.
- **Icons**: every symbol is a `GoKeysIcon` size: `.round` 14, `.control` 12, `.inline` 11, `.mark` 9. No `.font(.system(size:))` outside Theme.
- **Components**:
  - `PartHeading` (`[1]`, sound, category; large or one line; on a pad or the page): parts map, looper, editor windows.
  - Buttons: every button is `Button { … }.buttonStyle(…)` in one of four looks, a style each because each looks and means something different:
    - `PadButtonStyle` (regular, compact, square): changes the sound or the song, or saves it.
    - `QuietButtonStyle`: pressed often while playing, or switches what's shown.
    - `RoundButtonStyle`: the selected lane's round icons.
    - `IconButtonStyle`: a bare icon, on a pad or the page.
    No wrapper components for one kind of button (no Reset button): a button that can't act fades with `.inactive` and says why in its tooltip.
  - `MenuToggle` / `MenuChoice`: every ticked menu item.
  - `nameAlert`: every naming dialog.
  - `WaveStepper`: the layer's and the drum key's wave.

## Fourth pass: hierarchy, colour and readability

From screenshots of the main window, the Looper, Effects, the Keyboard sheet and Help (9 Dec). Contrast ratios are measured from Theme's colours (WCAG; 4.5 is the floor for small text).

### 1. Each colour has more than one meaning

| Colour | What it means today |
|---|---|
| Orange (lit) | the selected part, block or track; **and** the P-6 Granular row being heard |
| Silver | the selected choice in a pad group; **and** every ordinary, unselected lane and block; **and** on (Disconnect when connected) |
| Wine | every action (Save, Reset, Stop); **and** every unselected choice; **and** navigation (Effects, Help topics, Open MIDI Setup, Done); **and** the connection status |
| Grey, faded | unavailable (muted part, Effect 2 nothing goes through, Overdub while stopped) |

The result:
- A selected choice (Mono, Split, Off, Light) is the same silver as an ordinary lane, and its dark words are weaker than the white words on the wine pads around it. So the choice you've made reads as the background, and the ones you haven't read as the buttons.
- The Looper shows two orange rows (Granular and the selected track), so it's not clear which is selected.

**Proposed: one meaning per colour.**
- Orange: selected, and nothing else. Granular becomes a silver lane, with Heard shown by its icon and words.
- Silver: the lanes and blocks.
- In a pad choice group, the chosen pad is lit and the others recede: wine with its words dimmed (`onWineDim`), not full white.
- Wine at full strength: actions that change the sound or the song.
- Navigation and opening things (Effects, Help topics, Open MIDI Setup, Done): Quiet buttons, by the rule already written (Quiet switches what's shown).

### 2. Too many things at the same weight

- **The main window's top bar** has SAVE, EFFECTS and the connection status as three equal wine pads, and the editor has COMPARE and RESET PART as two more. Nothing says which matters.
- **Proposed order:**
  - Save, strong only while there's something to save (EDITED).
  - Effects, Quiet, since it opens a window.
  - The connection status as a status: a light and a name, quiet.
  - Compare and Reset as pads.
- **Effects has two Reset pads at the same weight**, Reset Effects (everything) and Reset Effect 1 (one block). They differ in scope, not importance. Keep both, but put Reset Effect 1 in the block's own header so its scope is visible.
- **Help's topic list is 11 wine caps pads.** That's a wall of the strongest button there is, for navigation. Proposed: Quiet buttons, words as they are.

### 3. Repeated information is noise

- **Looper:** "From P-6 · Any length" is the same on all 7 rows. Proposed: say it only where it differs from the default (From GO:KEYS, or a set length). The selected row keeps it.
- **Effects:** every part block has the changed dot. When everything is marked, nothing is. Proposed: mark a part only if its effect or sends differ from its sound's.
- **The sound count** appears twice (sidebar 1,408 and the search field's "1,408 sounds"). Keep the sidebar's.
- **Keyboard sheet:** the row "Stop all sound" has a button "STOP SOUND". Proposed: the row says what it's for ("Notes that hang") and the button says what it does.

### 4. Hierarchy of headings

- **Effects:** "Effect 1" over the editor is the same size and weight as its groups "Filter" and "Delay". Proposed: the editor's subject in the `.part` size, like a part's name over its editor; the groups stay as headings.
- **Edit panel:** a group heading ("Mono"), a well, then caps labels (VOICE, LEGATO) centred over choice rows. That's three levels for one setting, and the centred rows leave wide gaps that make scanning hard. Proposed: labels left-aligned over their controls, so the eye runs down one edge.

### 5. State not shown

- **Dependent controls stay live:** Cutoff is lit while Filter is Off. Proposed: a control whose switch is off is shown inactive, the way Effect 2 is when nothing goes through it.
- **Placeholders look like data:** Looper rows 6 and 7 ("No part") are as strong as real tracks. Proposed: faded, as a muted part is.
- **A clip barely stands out from an empty slot** on a silver row (track 4's "2 bars"). Proposed: a recorded clip is a solid darker fill with its words in `onSilver`, and empty slots are just the lane.
- **Seven solid black Record dots** down the Looper are the strongest marks in it. Proposed: the dot in `onSilverDim` until armed, accent when armed.

### 6. Readability (measured)

| Text | Contrast | |
|---|---|---|
| Lane small print on silver (`[2]`, category, "MIDI only · Channel 2") | 4.0, and **2.8** over the dots | below 4.5 |
| Small print on orange (`onLitDim`) | 3.9 | below 4.5 |
| Faint (unset star) | 2.3 | decorative only |
| Wine pad against the panel | **1.0** | a wine pad is told from the panel by hue alone, so a red-weak eye barely sees its edge |
| Text on wine / on panel | 11.8 / 11.7 | fine |

**Proposed:**
- Darken `onSilverDim` and `onLitDim` to reach 4.5 over the dots.
- Lift the wine pads' lightness a step so they separate from the panel by more than hue.

### 7. Symbols and names that collide

- **One symbol, two meanings:** Arm (looper) and Connecting (Help) both use the radio-waves symbol. Tempo and Keys (Keyboard sheet) share one dial symbol.
- **"The keyboard button":** Help calls it that, the sheet is titled Keyboard, and the button itself shows the device name ("GO:KEYS MIDI BLUETOOTH"). Proposed: the button reads "Keyboard" with its status light, and the device name moves into its tooltip.

### 8. The frame

The red body around the main window is the largest saturated area on screen and carries no information. It sits next to orange lanes and wine pads, so three reds compete. The darker red under a sheet reads calmer. This is the Look's choice; worth trying a darker frame red in the GO:KEYS look.

### Fourth pass: status

| | Done |
|---|---|
| 1. One meaning per colour | Orange only for the selected (Granular is a silver lane, faded while off). Choices not picked recede (`PadButtonStyle(choice:)`); actions stay full. Navigation is Quiet: Done, Effects, the Keyboard button, Open MIDI Setup, Open Effects / Editor, Help's index, About's links. Connect / Disconnect are plain pads (the light shows the connection). |
| 2. Weight | Save already shows only while there's something to save. The Keyboard button says Keyboard, the device in its tooltip. Effect 1's Reset sits beside its heading. |
| 3. Repetition | **Not doing.** In an app, repeating a live value on every row is fine: it changes per row. |
| 4. Headings | The effect being edited is a heading in the part size. The Edit panel's centred choice rows are left as they are, for now. |
| 5. State | An effect setting whose switch is off is shown inactive (`EffectType::needs`: cutoff, Humanizer drive, VS amp, Guitar amp pre-amp and speaker). Looper rows with no part fade. Empty slots fainter, clips stronger. An unlit Record dot is smaller. |
| 6. Contrast | Silver lifted to `A8A8A8` / `8E8E8E`, its small print `333333`: 4.55 over the dots, main text 6.3. Orange small print `4A1F02`: 5.0 (3.9 in the Dark theme, where even the main text is 4.9). Wine can't separate from the panel by lightness and stay wine; it keeps hue and dots. |
| 7. Symbols | Connecting has its own symbol (`link`); Tempo has a metronome. |
| 8. Frame | Left to the Look. |

## Windows: one layout (fifth pass)

Every window but the main one is built the same way, as the Drum Kit Editor already was:

1. **Header bar** (`WindowHeader`, on the panel): what the window is about, in the part's large type where it names something (the part, P-6), then its actions at the right. Effects' header holds Wiring and Reset Effects.
2. **Stage** (`.stage()`, the darker background, full width): what the settings are picked from. That's a kit's keys, the effects' flow, a sound's layer blocks, and the looper's tracks. In the Edit panel's Layers tab, where it sits inside the padded panel, it's an inset well (`.stage(inset: true)`).
3. **Settings** (on the panel): cards, tied to the picked block by the dotted rule.

The Layers diagram keeps its dotted groups (layers, one layer's path, mix and modulation) inside the stage: they say what belongs together; the stage gives the boundary.

### Open: quieter scroll bars

The thumbs are too visible with the Mac set to always show scroll bars. I tried swapping `NSScroller.preferredScrollerStyle` to overlay at launch (reverted in c0070e8). Only the Drum Kit keys' horizontal scroll view took it: the vertical ones (the list, the editors) kept the full bars. So SwiftUI sets their style some other way. Next try: set `scrollerStyle = .overlay` on each `NSScrollView` as it appears (one modifier, applied in one shared place, e.g. a scroll container component), and re-apply on `NSScroller.preferredScrollerStyleDidChangeNotification`.

## The UI's shared pieces (sixth pass, DRY)

Each thing below is written once; a change to it shows everywhere.

| Piece | Where it's used |
|---|---|
| `Scroller` | every scrolling area (12): a scroll bar change goes here |
| `.goKeysWindow(on:)` | every window's and sheet's ground: dark, the accent tint, its colour |
| `.panel()` | the main window's panels: the panel colour and the rounded corners |
| `WindowHeader` / `SheetHeader` | every window's header bar; a sheet's is one with Done |
| `.stage()` | what a window's settings are picked from, a section's room all round |
| `.blockSurface()`, `BlockFace`, `BlockType` | every block and pad of both diagrams (a layer's pad, All, path blocks, movers, effects, parts): one inset, one least height, one summary type |
| `Card(minHeight:padded:)`, `Well` | every card; settings cards one least height |
| `WindowCard` | the Edit panel's cards for Layers, Drum Kit and Effects |
| `PartHeading`, `GoKeys.lane(selected:)`, `Pad.picked` | a part's name, a lane's height and colour |
| `LaneButton` | the lanes' Mute, Solo, MIDI Only, Arm, Record, Capture, Overdub, Stop |
| `PadButtonStyle`, `QuietButtonStyle`, `RoundButtonStyle`, `IconButtonStyle` | every button: no system styles |
| `CellLabel`, `Note`, `EditedMark` | small caps labels, small print, the Edited mark |
| `EmptyMessage(connect:)` | every empty list or area |
| `DottedOutline(radius:)`, `Dotted`, `FlowArrow` | every dotted outline, line and arrow |
| `TargetTable` | the red pad's targets and a route's |
| `Symbol`, `Wording`, `GoKeysText`, `GoKeysIcon`, `GoKeys` sizes | every symbol, word, text style, icon size and size |

## The Looper on the system (seventh pass, 9 December 2026)

The first pass let quiet buttons stand in for "frequent, low-stakes" ones. That's undone: quiet is for getting about only.

- The scene buttons are compact pads, the same as Stop Clips beside them, because launching changes the song.
- Launch ½ / 1 / 2 bars is a pad choice, as Granular is.
- Timing has left the header for Keyboard Settings (P-6 Timing), using `PadStepper`. That removes the app's only popover, its only system steppers and the header's one-off icon button.
- Clip labels are inset `tight`, so "2 bars" fits at the tool windows' least width.
