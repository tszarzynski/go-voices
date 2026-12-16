# Decisions

What was decided, why, and when, in the user's words where they were
recorded. Read before proposing features or changing behaviour.

Each decision has a number (D-n): cite it in commits that act on it. A
decision is never edited away. When it changes, mark it *superseded by
D-m* and add the new one at the end of its section with the next free
number, so the reasoning stays. A decision is accepted unless it says
otherwise. Items
marked **(invariant n)** are rules that must always hold, each listed with
what enforces it in `invariants.md`.

Renumbered 16 Dec 2026, before merging into `main`, which had used the
same numbers first: the `presets` branch's commits before then cite D-58
to D-63 for what are now D-64 to D-69 (in order), and invariant 32 for
what is now invariant 34.
Open work is in `status.md`; the UI's rules in full are in
`../design-system.md` (Rules).

## Scope

- **D-1** · **The app exposes and edits what the GO:KEYS already does; it doesn't add
  instrument features** (4 Dec 2026: "the app is to modify and access
  existing functionality … not create completely new ones atm"). So no
  Local Off with the app playing notes, no arpeggiator, no stepped glide.
  Prefer exposing JUNO-DS/GO:KEYS parameters that exist; flag anything
  where the app generates or processes MIDI. A default, not a hard rule:
  the user can make exceptions (confirmed 10 Dec 2026), so not an invariant.
  - The Looper is the exception, built at the user's ask, and kept behind a
    feature switch (About › Experimental, off by default) until released.
- **D-2** · **Mac only for now** (2 Dec 2026): iPhone and iPad are parked, their code
  kept but not built. Mobile comes back as a performance app, Android first
  (`status.md`, Parked).
- **D-3** · **Up to 7 parts** (7 Dec 2026, released in 1.1.0; the ceiling confirmed
  10 Dec 2026): Loop Mix takes parts 8, 9 and 11–16, so 1–7 are the free
  run. Parts 1–7 the app doesn't play are silenced (level 0) and off the
  keys, so MIDI on their channels plays nothing. **(invariant 4)** Part 8 is
  only taken off the keys, never silenced: whether that's right is open
  (`status.md`).

## How the code is split

- **D-4** · **The core makes every decision; the shell only draws and passes things
  through.** MIDI framing, pacing and every SysEx byte are the core's
  (crux-midi `wire`, `Outbox`). **(invariant 5)**
- **D-5** · **The core works in values; the shell words them** (`Wording.swift`).
  All text on screen that isn't chrome comes from the core.
- **D-6** · **Drum kit and layers stay separate in code** (6 Dec 2026: "keep the clean
  separation between kit and layers views in code. they display in same
  window but do not merge them in any way"): their own view models, events
  and resets, even in one window. **(invariant 10)**
- **D-7** · **One home for each word, symbol and piece of UI**: core labels in
  `shared/src/words.rs`, app words in `Wording`, symbols in `Symbol`, text
  and icon sizes in `GoKeysText`/`GoKeysIcon`; UI written twice becomes a
  component. The user called a narrow fix lazy: sweep the whole app.
  **(invariant 11)**
- **D-8** · **crux-midi is shared with other projects:** changes to it stay additive
  and tidy; it's used by tag.

## MIDI and the keyboard

Facts, with how each was checked, are in `../go-keys-midi.md` and
`../hardware.md`. The ones that shape the code:

- **D-9** · Sounds go by bank select and program change; part settings and layers by
  DT1 SysEx to the temporary performance.
- **D-10** · **One message every 10 ms per keyboard:** faster bursts lose messages over
  Bluetooth. A newer write to the same place replaces one still waiting.
  **(invariant 2)**
- **D-11** · **Values of several bytes are read and written whole:** the keyboard
  ignores part of one. **(invariant 3)**
- **D-12** · **Patch Remain** is switched on at connect: held notes keep their sound
  when a part's sound changes (replaced seamless switching, 5 Dec 2026).
- **D-13** · A part's default effect and reverb send depend on its place (reverb send
  50, 60, 75 …), so **a part that moves or is copied keeps its own as a
  change**; a setup then has one form: no edit equals its part's default.
  **(invariant 7)**
- **D-14** · The GO:KEYS sends no MIDI clock, only Start/Stop with Loop Mix: without a
  P-6 the Looper runs its own clock at the keyboard's Tempo (probed 9 Dec
  2026).
- **D-65** · **An effect's controls listen on a part the keys play** (14 Dec
  2026, "let's try A"): the pads send only on those parts' channels, so an
  effect whose parts are all MIDI only (a backing track's, played by the
  Looper) listens on the first part the keys play, and the red pad still
  moves it; with a part through it on the keys, on the first such. Written
  again whenever which parts the keys play changes (MIDI only, a track
  armed for the keys).

## Sounds, parts and presets

- **D-15** · **Picking a sound keeps the Part tab's settings, and resets the sound's
  layer and drum edits** (the keyboard starts the new sound as made). The
  app says so when edits are replaced, with Undo.
- **D-16** · **Add Part copies the selected part** (its sound and settings, effect and
  reverb send included). Broadly right, but the user wants to discuss what it
  should copy (`status.md`).
- **D-17** · **A preset keeps everything about an arrangement** but the keyboard's Keys
  settings (velocity, curve, master tune, transpose), which belong to the
  keyboard.
- **D-18** · Labels are a synth player's words; each tooltip ends with Roland's name
  for the setting (5 Dec 2026: "i like your idea with tooltips";
  `shared/src/roland.rs`).
- **D-19** · Mute is kept in presets; solo isn't.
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
  (11 Dec 2026). ↑/↓ on a knob still merge (`status.md`).
- **D-27** · Unavailable while the Looper records, counts in or overdubs.
- **D-28** · A solo stays only while its part is clearly the same part; otherwise it
  ends.
- **D-29** · ⌘Z is a text field's own while it has typing to undo, the app's otherwise
  (read from AppKit's first responder, not from editing notifications).

## The Looper (behind its switch)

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
- **D-69** · **Presets in groups** (15 Dec 2026, "go"; "it is a grouping
  really"; "do not put behaviour in name"): one library, as before; each
  preset says plainly what it is ("all presets have clear attributes":
  factory or mine, published or draft): one that came with the app is
  marked `"factory": {"kind": "sound" | "backing" | "demo", "draft":
  true}` (draft left out once published); none, the person's own. A copy
  saved as new is theirs alone, no kind, no draft ("that's mine and mine
  only"), and no link to where it came from. The app's own carry their
  kind in `classics.json`, the song tool marking each song by the list
  it's made from; songs named "Ride, 139 bpm", no "Backing:" or "Song".
  The sidebar's own Presets section ("go with a", 15 Dec 2026): All
  Presets, Yours, Sound Presets, Backing Tracks, Demo Songs, Drafts (each draft also in its kind's
  list, with a Draft label), each with an icon; one with none left out,
  but Yours (so the Looper's stay hidden while it's off). All Presets
  lists them group by group, each under its name, as sounds are by
  category. Saved as new: Yours, and the list follows; saved over
  or renamed: where it was. 1.2.0's settings, converted: a preset still by
  the name 1.2.0 recorded it added under is a sound. No link to the app's
  preset a copy came from.
- **D-68** · **The library's first cleanup** (14 Dec 2026, "yes remove
  what we agreed to remove"): Rip Groove C kept, to be worked on; Rip
  Groove A, B and Bass and Flanged MS Lead out of new libraries (people
  who have them keep them). Of the drafts, Big Fun Brutal Chord and Good
  Life Stab A and A2 kept, and Good Life Own added (the person's own
  preset); Big Fun Stab A, B, C, Saw Stab and Agoria, Good Life, Stab A1,
  A3 and B removed. 15 Dec: All I Need Guitar, Strings, Wurly, Split,
  Dreamy Rhodes, Good Life Bass, Stab A2 out; Stab A, Own one, Good Life Stab.
- **D-67** · **Presets are drafts until published** (14 Dec 2026, option
  A: "i want to have a full control that nothing gets published
  accidentally"): each preset the app comes with is a draft unless it's
  marked with the release it first came with; drafts only in a build from
  source, never a release (invariant 34). The 48 released are marked
  1.0.1. Marking one published is a commit of its own, saying why.
- **D-66** · **A one-shot can stop its part** (14 Dec 2026, "let's go
  with a", option 1): a clip set to play once has a second tick, Then
  Stop, under Play Once in its menu; when it's played its part stops
  instead of going back. Undoable, kept with the song (`"stops"`, left
  out unless set; a build without it goes back). Made a loop again, it no
  longer stops. For endings: each backing track's last scene, Ending.
  A scene whose clips are all fills (one-shots that go back) leaves the
  tracks with none playing, so a fill plays over the band; any other
  scene stops them, as before ("go with a", 14 Dec 2026).
- **D-64** · **Song presets** (13 Dec 2026): app presets with Looper clips
  (Good Life, Gypsy Woman, Amen Roller; then Ride, Can You Feel It, Piano
  House Groove, the two ours made backing tracks 15 Dec; then "Backing: …"
  tracks, "mostly drums and bass lines", chords quiet and in some scenes,
  each section's chords in its bass clip's name), written as step grids in
  `tools/songs/songs.py`. Added the first time the Looper is on, not at
  launch ("once the Looper is on"); hidden in the browser while it's off,
  kept ("hide them everywhere"; a copy saved is the person's, shown); in
  every Undo step, never one of their own. Their hook lines are as the
  sources give them on `presets` only ("exact now, decide later"): whether
  they ship so, or rewritten in the same style, is decided before `main`.

## UI

The rules in full, with their components, are in `../design-system.md`. The
ones the user has had to repeat:

- **D-35** · **Settings cards share one minimum height,** and cards side by side match
  ("i asked you like hundred times"). Check side-by-side cards in Effects and
  the Edit panel after any layout change. **(invariant 13)**
- **D-36** · **Part and track numbers are always `[n]`,** never rings or badges
  (9 Dec 2026: "strong no… square brackets always"). **(invariant 14)**
- **D-37** · **No borders or outlines; no amber in pictures** (the selected part's
  orange is too strong for diagrams; pick out with silver).
- **D-38** · **A switch is a label plus one Off/On pad,** silver on On, only for a real
  on/off. Two or three values are a choice row or menu; actions (Play) stay
  wine, their state in a readout.
- **D-39** · **Diagram lines stay dotted;** a path is picked out by fading the rest,
  never by a solid or thicker line (8 Dec 2026).
- **D-40** · **Repeated live information is fine** (a value on every row): don't
  propose hiding it as noise.
- **D-41** · Window names say what they are (Layers Editor, Drum Kit Editor), never
  generic ("Sound window").

## Docs

- **D-42** · The docs site borrows the app's colours and type, not its controls: plain
  buttons, no pad textures (6 Dec 2026: "you overdid it a bit").
- **D-43** · Nothing about the Looper or the P-6 on the published site or in Help shown
  while the Looper is off (10 Dec 2026). Its text goes in
  `docs/guide/looper.md` and Help's Looper topic.
- **D-44** · User-facing docs are plain and neutral; release notes are where changes
  from earlier versions are described.
- **D-51** · How the sound is made (a note from key to output, with diagrams) is a docs
  page, first under Using the app; not in Help, which "does not need this
  level of detail" (11 Dec 2026). Its diagrams are SVG in the page, drawn
  by `tools/diagrams/build.py` in the docs' colours and type; only the
  keyboard's oddities that explain a silence, the rest linked.
- **D-52** · How the app is built is a docs page under Development; how the app talks
  to the keyboard opens The GO:KEYS over MIDI (11 Dec 2026). Other platforms
  appear as one dashed "another platform" box, not named with their status:
  public docs show what exists, not the roadmap.

## Not doing

With the reason; also listed in `status.md`.

- **D-45** · Master EQ: the JUNO-DS map gives it no address.
- **D-46** · Different bend up and down: "sounds niche" (5 Dec 2026).
- **D-47** · The kit's own effect in the Effects window: Effect 1 and 2 already work on
  a kit's part.
- **D-48** · Seamless switching: replaced by Patch Remain (5 Dec 2026, "remove
  seamless").
- **D-49** · A drum-kit preset marked on its lane in the presets' maps (10 Dec 2026).
- **D-50** · Back to One Sound and the One/Split/Layer starts: Add Part and Remove do it
  more safely (10 Dec 2026).
