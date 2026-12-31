# Decisions, archived

Settled decisions moved out of `decisions.md` to keep it short; still in
force unless marked otherwise. Numbers as there.

## Scope (archived 29 Dec 2026)

- **D-2** · **Mac only for now** (2 Dec 2026): iPhone and iPad are parked, their code
  kept but not built. Mobile comes back as a performance app, Android first
  (`status.md`, Parked).
- **D-3** · **Up to 7 parts** (7 Dec 2026, released in 1.1.0; the ceiling confirmed
  10 Dec 2026): Loop Mix takes parts 8, 9 and 11–16, so 1–7 are the free
  run. Parts 1–7 the app doesn't play are silenced (level 0) and off the
  keys, so MIDI on their channels plays nothing. **(invariant 4)** Part 8 is
  only taken off the keys, never silenced, so Loop Mix keeps it: kept so
  for good (31 Dec 2026, "Keep as is"), no keyboard check needed.

## Sounds, parts and presets: safe to change (11 Dec 2026)

- **D-53** · **Presets keep an effect's type by Roland's MFX number,** never by its
  place in the app's list (11 Dec 2026: the place made the list's order
  part of every preset, "extremely bad programming"). Settings from before
  are converted once when read (now `schema/v1.rs`, D-54). Made invariant
  30 at the user's word (11 Dec 2026, "yes"), with the reverb, chorus and
  temperament choices given fixed values.
- **D-54** · **The settings are kept in a format of their own,** apart from the
  app's types (11 Dec 2026, "go"; the user: long-term solutions, not
  workarounds, guards second). Versioned (`"format": "2"`), each older
  format converted once and its copy kept, a newer build's never saved
  over (a notice says so). Format 2 keeps every value, defaults included,
  each setting by a name of its own, effect settings by Roland's slot, the
  app's own presets by id. Stored under a new key so 1.2.0 keeps its own
  copy. Hand-rolled with serde's tagged formats rather than a crate: the
  versioning crates need `std`, are young, or put the history on the app's
  types. `insta` (tests only) fixes each format's look on disk.
- **D-55** · **The core refuses what the keyboard mustn't get** (11 Dec 2026,
  "go"): a data set is built only of 7-bit bytes (`codec::U7`, invariant
  31), and one outside the writable list is never sent (invariant 16, the
  list moved from the tests into `go_keys`). Every setting names its
  encoding and range: no default for one left out. Own type rather than
  wmidi's `U7`, which brings a MIDI model the app doesn't use.
- **D-56** · **What's decided is declared, case by case** (11 Dec 2026, "go";
  the reviews' B1–B7). Settings kept and sent come from the settings
  themselves (`Control::every`), not the panels showing them; groups,
  cards, menu groups, switches and each event's origin are named values
  in matches without a catch-all, never words compared or places in a
  list; the core sends the Mac app what it had worked out itself (the
  effect menu's values, each part's way through the effects). A catch-all
  stays only where it's the right meaning (display text), with its reason;
  clippy refuses one anywhere else data is decided.
- **D-57** · **Safe by checks, not by memory** (11 Dec 2026: the process
  "feels a little bit weak as it depends on you following the rules").
  First the design makes the mistake impossible (D-54 to D-56). Where it
  can't, a check that runs without the agent catches it: the pre-commit
  and commit-msg hooks, CI on every push. What's kept and what's sent for
  kept settings are snapshotted (from the released code); changing either
  fails until accepted, and the commit says why (`Saved-data:`,
  `Sounds-changed:`), which the hook and CI refuse without. Mutation tests
  over the code that reads and writes the settings (`just mutants`) run
  before each release: a change no test notices is a missing check, added
  before the tag. The agent's habits (the review's change-safety
  questions, a spec's "Saved data" line) are the third line, not the first.
  Each check earns its cost (review of 12 Dec 2026): no snapshot of the
  classics (editing one never changes copies already kept; each is
  checked to play as written); a released format's snapshot isn't frozen
  (a new setting changes it), each release keeps a file it wrote as a
  fixture instead, which `just invariants` asks for.

- **D-16** · **Add Part copies the selected part** (its sound and settings, effect and
  reverb send included). Replaced by D-84 (31 Dec 2026, "A fresh start").

## Undo (10 December 2026)

- **D-20** · **What a preset keeps is undoable; nothing else is.** Undo tracks outcomes,
  not actions: a step is what was kept before a change (what plays, the
  looper's clips, the presets), recorded where the settings are kept
  (`keep`). New features are undoable without registering anything.
  **(invariant 8)**
- **D-21** · Out of Undo: playing live (launch, stop, arm, solo, compare), preferences,
  what's shown, favourites and recents.
- **D-22** · The preset library is undoable, so Delete and Update need no
  confirmation dialogs.
- **D-23** · Looper track mute is undoable, as in Ableton.
- **D-24** · **Undo sends the keyboard only what differs,** compared byte by byte, as
  whole messages; a part whose sound changes is written whole. Looper clips
  are put back slot by slot; the rest play on. **(invariant 9)**
- **D-25** · Changes of the same kind in a row are one step (a knob turn, sounds picked
  one after another on a part, an overdub pass), with no time window.
  *Superseded for drags by D-26.*
- **D-26** · A step ends where its drag ends: two separate turns of the same
  knob are two steps (the user, 10 Dec 2026); so are two drags of any
  control (ranges, a part's keys, step bars: option A, 11 Dec 2026). A
  stroke across the step LFO's or an effect pattern's bars is one step
  (11 Dec 2026). ↑/↓ on a knob: one step until a second without a press
  (31 Dec 2026, "A step per pause"; checked on the GO:KEYS: "works, first undo
  back to 3, then 0"); a part's keys band and a layer's velocity range,
  each dragged twice, two steps (31 Dec: "it works").
- **D-27** · Unavailable while the Looper records, counts in or overdubs.
- **D-28** · A solo stays only while its part is clearly the same part; otherwise it
  ends.
- **D-29** · ⌘Z is a text field's own while it has typing to undo, the app's otherwise
  (read from AppKit's first responder, not from editing notifications).

## Keyboard and MIDI

- **D-60** · **What the editor shows is what the keyboard holds** is
  invariant 32 (15 Dec 2026, "yes add it as rule 30"; 30 was taken).
  Found by mutation testing: tests went through the app's own tables
  and looked at the screen, so a byte written to the wrong place or not
  at all could pass. Checked now after every test step, and against
  Roland's own address table.

## The Looper's start (8 to 10 December 2026)

- **D-30** · Familiar to Ableton users without copying everything (8 Dec 2026): clip
  names yes, clip colours no; Capture; arming separate from selecting.
- **D-31** · Live effects dropped (8 Dec 2026): the GO:KEYS goes through the P-6's mix
  in, so its filter and effects already do this. The P-6's pads and CTRL
  knobs aren't used.
- **D-32** · Generates MIDI, which goes against the scope above: that's why it stays
  experimental until the user says otherwise.
- **D-33** · **The count-in rule is decided** (confirmed 10 Dec 2026) and stays as
  built: Record pressed under half a launch interval before a launch point
  waits for the next one (Ableton always starts at the next).
- **D-34** · Picking each part's sound from the Looper's own screen is for the mobile
  app only, after UX research; the Mac Looper doesn't get it.

## The library's first cleanup (14 to 15 December 2026)

- **D-68** · **The library's first cleanup** (14 Dec 2026, "yes remove
  what we agreed to remove"): Rip Groove C kept, to be worked on; Rip
  Groove A, B and Bass and Flanged MS Lead out of new libraries (people
  who have them keep them). Of the drafts, Big Fun Brutal Chord and Good
  Life Stab A and A2 kept, and Good Life Own added (the person's own
  preset); Big Fun Stab A, B, C, Saw Stab and Agoria, Good Life, Stab A1,
  A3 and B removed. 15 Dec: All I Need Guitar, Strings, Wurly, Split,
  Dreamy Rhodes, Good Life Bass, Stab A2 out; Stab A, Own one, Good Life Stab.

## The Looper's arms and one-shots (14 December 2026)

- **D-58** · **A preset recalled leaves no Looper track armed** (14 Dec 2026,
  "let's do 1"): an arm carried over sent whatever the P-6 played,
  its own pattern included, to the new preset's part. New does the same;
  Undo of either leaves the arms off.
- **D-66** · **A one-shot can stop its part** (14 Dec 2026, "let's go
  with a", option 1): a clip set to play once has a second tick, Then
  Stop, under Play Once in its menu; when it's played its part stops
  instead of going back. Undoable, kept with the song (`"stops"`, left
  out unless set; a build without it goes back). Made a loop again, it no
  longer stops. For endings: each backing track's last scene, Ending.
  A scene whose clips are all fills (one-shots that go back) leaves the
  tracks with none playing, so a fill plays over the band; any other
  scene stops them, as before ("go with a", 14 Dec 2026).
- **D-35** · **Settings cards share one minimum height,** and cards side by side match
  ("i asked you like hundred times"). Check side-by-side cards in Effects and
  the Edit panel after any layout change. **(invariant 13)**
- **D-45** · Master EQ: the JUNO-DS map gives it no address.
- **D-46** · Different bend up and down: "sounds niche" (5 Dec 2026).
- **D-47** · The kit's own effect in the Effects window: Effect 1 and 2 already work on
  a kit's part.
- **D-48** · Seamless switching: replaced by Patch Remain (5 Dec 2026, "remove
  seamless").
- **D-49** · A drum-kit preset marked on its lane in the presets' maps (10 Dec 2026).
- **D-50** · Back to One Sound and the One/Split/Layer starts: Add Part and Remove do it
  more safely (10 Dec 2026).
