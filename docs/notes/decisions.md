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
- **D-63** · **The shell redraws only what changed** (15 Dec 2026, "yes fix
  it and make sure we remember this decision for the future"): the core
  sends the whole view model after every change (Crux's way) and the
  shell's `ViewStore` takes in each field only when it changes; each
  window's root and the menus read only their own fields and pass values
  down. Found as the Window menu jumping: the app's body read the whole
  model, so every render (each Looper bar) rebuilt the menu bar. Invariant
  33 checks it. The main window still reads the whole model (most of it
  shows there); splitting it is a later step.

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
- **D-60** · **What the editor shows is what the keyboard holds** is
  invariant 32 (15 Dec 2026, "yes add it as rule 30"; 30 was taken).
  Found by mutation testing: tests went through the app's own tables
  and looked at the screen, so a byte written to the wrong place or not
  at all could pass. Checked now after every test step, and against
  Roland's own address table.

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
- **D-59** · **An effect type is one entry, its settings known by number**
  (14 Dec 2026, "make sure to do it in a clean way so we do not have
  issues like previously with array positional references"). Each
  setting is known by its parameter's number (`mfx::Slot`) everywhere,
  never its place in the list; it names its own card, and the type its
  effect controls and its pattern's words. No table keyed by a type's or
  a setting's name, so a type added is one entry. Locked first by a
  snapshot of every type as shown, sent and kept, unchanged by the move.
  Then the nine types the app didn't offer (spec approved 14 Dec, "yes
  go, but be careful not to break anything"): laid out by the Parameter
  Guide's lists, as the factory scan found every type; a Lo-fi group in
  the menu, with Lo-fi noise and Lo-fi compress moved into it. The
  keyboard doesn't load a type's starting values when it's set over MIDI
  (probed, at the user's word), so they're the INTEGRA-7 Editor's for
  Ring mod, Gate and Bit crusher and the app's own for the rest, to hear.
- **D-61** · **A value reads the same wherever it's shown** (15 Dec 2026,
  "yes, match them as recommended"): a drum key's Alternate pan and
  Random pitch as a layer's (L63…R63; Off, ±1¢…), and a dotted note
  "1/16." in layers as in effects, the layers taking the effects' list.
- **D-62** · **Only what the user does ends a Compare** (15 Dec 2026,
  "of course"): launch, a kit read's check and the Looper's own clock
  leave it held; they ended it by accident since Compare was rewritten.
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
- **D-58** · **A preset recalled leaves no Looper track armed** (14 Dec 2026,
  "let's do 1"): an arm carried over sent whatever the P-6 played,
  its own pattern included, to the new preset's part. New does the same;
  Undo of either leaves the arms off.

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
- **D-70** · **Every shortcut has a menu item** (16 Dec 2026, "looks good"):
  File holds the preset (New, Save, Save as New), Edit has Search Sounds
  instead of macOS's Find, Spelling and text submenus, and a Part menu picks,
  mutes (a submenu), steps sounds and opens Edit; window tabs off. A
  shortcut on a hidden button can't be found. Those items act only in the
  main window, with no sheet or question over it ("only main window should
  have all options"): its questions show there, and in an editor they'd end
  a layer's solo.
  (D-70, not D-64: `presets` holds D-64 to D-69.)
- **D-73** · **The favourite star is the sound list's alone** (16 Dec 2026, "we
  remove fav buttons from part … and only keep in browser"): the lanes
  have none. A selected part too narrow for its round buttons puts its
  keys and bare buttons under its name. (D-73: `presets` holds D-71, D-72.)

## Docs

- **D-74** · **Help is the guide on the web** (16 Dec 2026, "link straight
  to the github pages … everything should be covered on github help
  pages"): no Help window. Help › Go:Voices Help (⌘?) opens the docs site;
  Looper Help, while the Looper is on, its unlisted page (D-43). Whatever
  the window said is in the guide first; the guide is the one place to
  keep up to date.

- **D-42** · The docs site borrows the app's colours and type, not its controls: plain
  buttons, no pad textures (6 Dec 2026: "you overdid it a bit").
- **D-43** · Nothing about the Looper or the P-6 on the published site or in Help shown
  while the Looper is off (10 Dec 2026). Its text goes in
  `docs/guide/looper.md`: since D-74 published but unlisted (not in the
  menu or search, no other page links it), opened only from the Help menu
  while the Looper is on ("behind feature flags when necessary", 16 Dec
  2026).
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
